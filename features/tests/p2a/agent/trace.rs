//! Compare raw observations in memory. Retain only counts and classifications.
use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::super::observe::Snapshot;
use super::client::Run;
use super::provider::Exchange;
use super::{Fault, Result, array, field, string};

const LINK: Fault = Fault::Fail("inconsistent tool identity or result");
const EVENTS: Fault = Fault::Fail("invalid agent provider event sequence");

#[derive(Default)]
pub(super) struct Identities {
    runs: BTreeSet<String>,
    requests: BTreeSet<String>,
    engine: BTreeSet<u64>,
    tools: BTreeSet<String>,
}

impl Identities {
    pub(super) fn after_discovery(snapshot: &Snapshot) -> Result<Self> {
        if snapshot.requests.len() != 2 || snapshot.dispatches() != 0 {
            return Err(Fault::Fail("unexpected activity before agent admission"));
        }
        Ok(Self {
            requests: snapshot.requests.keys().map(ToString::to_string).collect(),
            ..Self::default()
        })
    }
}

struct Call {
    id: String,
    name: String,
    input: Value,
    result: Value,
}

fn parse(text: &str) -> Result<Value> {
    serde_json::from_str(text).map_err(|_| LINK)
}

fn output(value: &Value) -> Result<Value> {
    let [block] = array(value, "/content")? else {
        return Err(LINK);
    };
    if value.get("isError") != Some(&json!(false)) || string(block, "/type")? != "text" {
        return Err(LINK);
    }
    parse(string(block, "/text")?)
}

fn calls(run: &Run, names: &[Value], job: &Value, ids: &mut Identities) -> Result<Vec<Call>> {
    let mut calls = Vec::new();
    for (i, (input, expected)) in [
        ("/placeInput", "/placeOutput"), ("/weatherInput", "/weatherOutput"),
    ].into_iter().enumerate() {
        let start = run.calls.get(i).ok_or(LINK)?;
        let end = run.results.get(i).ok_or(LINK)?;
        let id = string(start, "/id")?;
        let name = string(start, "/name")?;
        let args = parse(string(start, "/arguments_json")?)?;
        let result = parse(string(end, "/content")?)?;
        if id.trim().is_empty() || !ids.tools.insert(id.to_owned())
            || names.get(i).and_then(Value::as_str) != Some(name)
            || string(end, "/id")? != id || string(end, "/name")? != name
            || start.get("call_index") != Some(&json!(0)) || end.get("call_index") != Some(&json!(0))
            || end.get("success") != Some(&json!(true))
            || &args != field(job, input)? || &output(&result)? != field(job, expected)?
        {
            return Err(LINK);
        }
        calls.push(Call { id: id.to_owned(), name: name.to_owned(), input: args, result });
    }
    let [place, weather] = calls.as_slice() else { return Err(LINK) };
    if string(&output(&place.result)?, "/id")? != string(&weather.input, "/id")? {
        return Err(LINK);
    }
    Ok(calls)
}

fn advertised(body: &Value, names: &[Value]) -> Result<bool> {
    let tools = array(body, "/tools")?;
    Ok(tools.len() == 2 && names.len() == 2 && names.iter().all(|name| {
        tools.iter().filter(|tool| {
            tool.pointer("/function/name") == Some(name) && tool.get("type") == Some(&json!("function"))
        }).count() == 1
    }))
}

fn replayed(body: &Value, input: &str, previous: &[Call]) -> Result<bool> {
    let mut users = 0;
    let mut pending = false;
    let mut seen = 0;
    for message in array(body, "/messages")? {
        match string(message, "/role")? {
            "user" => {
                users += 1;
                let text = field(message, "/content")?;
                let matches = text.as_str().is_some_and(|text| text.contains(input))
                    || text.as_array().is_some_and(|parts| parts.iter().any(|part| {
                        part.get("text").and_then(Value::as_str).is_some_and(|s| s.contains(input))
                    }));
                if !matches || pending || seen != 0 {
                    return Ok(false);
                }
            }
            "assistant" => {
                let [call] = array(message, "/tool_calls")? else { return Ok(false) };
                let Some(expected) = previous.get(seen) else { return Ok(false) };
                if users != 1 || pending || string(call, "/type")? != "function"
                    || string(call, "/id")? != expected.id
                    || string(call, "/function/name")? != expected.name
                    || parse(string(call, "/function/arguments")?)? != expected.input
                {
                    return Ok(false);
                }
                pending = true;
            }
            "tool" => {
                let Some(expected) = previous.get(seen) else { return Ok(false) };
                if !pending || string(message, "/tool_call_id")? != expected.id
                    || parse(string(message, "/content")?)? != expected.result
                {
                    return Ok(false);
                }
                pending = false;
                seen += 1;
            }
            "system" | "developer" => {}
            _ => return Ok(false),
        }
    }
    Ok(users == 1 && !pending && seen == previous.len())
}

fn streamed(exchange: &Exchange, model: &str, expected: Option<&Call>) -> Result<(Value, String)> {
    let events = exchange.wire.events()?;
    let [deltas @ .., finish, accounting, done] = events.as_slice() else {
        return Err(EVENTS);
    };
    if done.data.is_some() || events.iter().take(events.len() - 1).any(|event| {
        event.data.as_ref().is_none_or(|v| {
            v.get("error").is_some() || v.get("model").and_then(Value::as_str) != Some(model)
        })
    }) {
        return Err(EVENTS);
    }
    let accounting = accounting.data.as_ref().ok_or(EVENTS)?;
    let finish = finish.data.as_ref().ok_or(EVENTS)?;
    let reason = if expected.is_some() { "tool_calls" } else { "stop" };
    if !array(accounting, "/choices")?.is_empty()
        || finish.get("usage").is_some() || array(finish, "/choices")?.len() != 1
        || string(finish, "/choices/0/finish_reason")? != reason
        || finish.pointer("/choices/0/delta/tool_calls").is_some()
    {
        return Err(EVENTS);
    }
    let mut opened = false;
    let mut arguments = String::new();
    let mut answer = String::new();
    for event in deltas {
        let data = event.data.as_ref().ok_or(EVENTS)?;
        let [choice] = array(data, "/choices")? else { return Err(EVENTS) };
        if data.get("usage").is_some() || !field(choice, "/finish_reason")?.is_null() {
            return Err(EVENTS);
        }
        let delta = field(choice, "/delta")?;
        if let Some(content) = delta.get("content") {
            answer.push_str(content.as_str().ok_or(EVENTS)?);
        }
        if let Some(fragments) = delta.get("tool_calls") {
            let [fragment] = fragments.as_array().ok_or(LINK)?.as_slice() else { return Err(LINK) };
            let call = expected.ok_or(LINK)?;
            if fragment.get("index") != Some(&json!(0)) {
                return Err(LINK);
            }
            if !opened {
                if string(fragment, "/id")? != call.id || string(fragment, "/type")? != "function"
                    || string(fragment, "/function/name")? != call.name
                {
                    return Err(LINK);
                }
                opened = true;
            } else if fragment.get("id").is_some() || fragment.pointer("/function/name").is_some() {
                return Err(LINK);
            }
            if let Some(part) = fragment.pointer("/function/arguments") {
                arguments.push_str(part.as_str().ok_or(LINK)?);
            }
        }
    }
    if let Some(call) = expected
        && (!opened || parse(&arguments)? != call.input)
    {
        return Err(LINK);
    }
    Ok((field(accounting, "/usage")?.clone(), answer))
}

fn facts(answer: &str, job: &Value) -> Result<bool> {
    let district = string(job, "/placeOutput/district")?.to_lowercase();
    let celsius = field(job, "/weatherOutput/celsius")?.as_u64().ok_or(LINK)?.to_string();
    let text = answer.to_lowercase().replace(['*', '`', '_'], "");
    let district_seen = text.match_indices(&district).any(|(at, district)| {
        !text.get(..at).and_then(|s| s.chars().next_back()).is_some_and(char::is_alphanumeric)
            && !text.get(at + district.len()..).and_then(|s| s.chars().next())
                .is_some_and(char::is_alphanumeric)
    });
    let temperature_seen = text.match_indices(&celsius).any(|(at, number)| {
        let Some(before) = text.get(..at) else { return false };
        let Some(after) = text.get(at + number.len()..) else { return false };
        if before.ends_with(char::is_alphanumeric) || before.ends_with('.')
            || before.trim_end().ends_with(['-', '−'])
        {
            return false;
        }
        let suffix = after.trim_start();
        let unit = if let Some(suffix) = suffix.strip_prefix('°') {
            suffix.trim_start().strip_prefix('c')
        } else {
            suffix.strip_prefix("degrees").unwrap_or(suffix).trim_start().strip_prefix("celsius")
        };
        unit.is_some_and(|tail| !tail.starts_with(char::is_alphanumeric))
    });
    Ok(district_seen && temperature_seen)
}

pub(super) fn summarize(
    live: &super::live::Live<'_>, exchanges: &[Exchange], run: &Run,
    fixture: &Value, job: &Value, ids: &mut Identities,
) -> Result<Value> {
    let snapshot: Snapshot = live.observer.snapshot()?;
    let names = array(fixture, "/providerNames")?;
    let calls = calls(run, names, job, ids)?;
    let mut turns = Vec::new();
    let mut final_answer = String::new();
    for (i, exchange) in exchanges.iter().enumerate() {
        let request = exchange.wire.request_id(&snapshot)?;
        let done = snapshot.request(&request)?.done()?;
        if !ids.requests.insert(request) || !ids.engine.insert(done.request_id) {
            return Err(Fault::Fail("duplicate agent request identity"));
        }
        let (usage, visible) = streamed(exchange, &live.model, calls.get(i))?;
        let previous = calls.get(..i).ok_or(LINK)?;
        let replay = replayed(&exchange.body, string(job, "/input")?, previous)?;
        turns.push(json!({
            "engine_id":done.request_id, "engine":[done.prompt_tokens, done.completion_tokens],
            "gateway":[usage.get("prompt_tokens"), usage.get("completion_tokens"), usage.get("total_tokens")],
            "advertised":advertised(&exchange.body, names)?, "replayed":replay,
            "bytes":exchange.wire.body.len(), "call":calls.get(i).is_some()
        }));
        final_answer = visible;
    }
    Ok(json!({
        "unique_run":ids.runs.insert(run.id.clone()), "events":run.events, "bytes":run.bytes,
        "model":string(&run.usage, "/model")? == live.model,
        "turns":turns, "calls":run.calls.len(), "results":run.results.len(),
        "client":[run.usage.get("input_tokens"),run.usage.get("output_tokens"),run.usage.get("total_tokens")],
        "facts":facts(&run.answer, job)? && facts(&final_answer, job)?,
        "linked":snapshot.requests.len() == ids.requests.len() && snapshot.dispatches() == ids.engine.len()
    }))
}
