//! Native run admission and the default AG-UI projection at UAR 06c7a0e5.
//! Only the fixture input, catalog identities and discovered model go to UAR.
use std::net::SocketAddr;
use std::time::Duration;

use reqwest::{Client, RequestBuilder};
use serde_json::{Value, json};

use super::{Fault, Result, array, field, string};

const HTTP: Fault = Fault::Fail("authenticated UAR exchange failed");
const SSE: Fault = Fault::Fail("invalid UAR run stream");
const AGENT: &str = "weather-observer";

pub(super) struct Run {
    pub id: String,
    pub calls: Vec<Value>,
    pub results: Vec<Value>,
    pub answer: String,
    pub usage: Value,
    pub events: usize,
    pub bytes: usize,
}

fn artifact(model: &str, names: &[Value]) -> Value {
    json!({
        "version": "1.0.0", "kind": "agent", "id": AGENT,
        "metadata": {"title":"Weather", "description":"Local weather"},
        "runtime": {"entry":"default"},
        "policy": {
            "provider":{"default":{"provider":"rustysplash", "model":model}, "fallbacks":[]},
            "tools":{"allow":names, "execution_mode":"direct", "max_concurrent":1},
            "skills":{"max_active":0}
        },
        "prompt":{"system":""}, "memory":{"conversation":{"enabled":false}},
        "schemas":{}, "tools":{}, "ui":{},
        "extensions":{"uar.run_policy":{
            "skills":{"mode":"none"}, "tool_approval":"auto",
            "mcp_servers":{"mode":"selected", "ids":["weather"]}
        }}
    })
}

async fn receive(
    addr: SocketAddr, request: RequestBuilder, token: &str, media: &str, limit: usize,
) -> Result<Vec<u8>> {
    let mut response = request.bearer_auth(token).send().await.map_err(|_| HTTP)?;
    let content_type = response.headers().get("content-type")
        .and_then(|v| v.to_str().ok()).and_then(|v| v.split(';').next());
    if response.remote_addr() != Some(addr)
        || response.status().as_u16() != 200 || content_type != Some(media)
    {
        return Err(HTTP);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| HTTP)? {
        if body.len().saturating_add(chunk.len()) > limit {
            return Err(Fault::Blocked("UAR observation capacity exhausted"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

pub(super) async fn run(
    addr: SocketAddr, token: &str, model: &str, fixture: &Value, job: &Value,
) -> Result<Run> {
    if !addr.ip().is_loopback() || token.is_empty() {
        return Err(Fault::Blocked("missing isolated UAR endpoint or credential"));
    }
    let client = Client::builder()
        .http1_only().no_proxy().redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never()).pool_max_idle_per_host(0)
        .timeout(Duration::from_secs(35)).build().map_err(|_| HTTP)?;
    let request = client.post(format!("http://{addr}/api/uar/runs")).json(&json!({
        "input":string(job, "/input")?,
        "artifact":artifact(model, array(fixture, "/providerNames")?)
    }));
    let created = receive(addr, request, token, "application/json", 1 << 20).await?;
    let created: Value = serde_json::from_slice(&created).map_err(|_| HTTP)?;
    let id = string(&created, "/run_id")?;
    if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') {
        return Err(HTTP);
    }
    let path = format!("/api/uar/runs/{id}");
    let result = async {
        let stream = format!("{path}/stream");
        if string(&created, "/stream_url")? != stream
            || created.get("seeded_messages").and_then(Value::as_u64) != Some(0)
        {
            return Err(Fault::Fail("unexpected UAR run or initial history"));
        }
        let request = client.get(format!("http://{addr}{stream}"))
            .timeout(Duration::from_secs(3 * 610));
        let body = receive(addr, request, token, "text/event-stream", 32 << 20).await?;
        parse(id, &body)
    }.await;
    if result.is_err() {
        // Closing a subscription does not cancel native runs. The service
        // scope also stops the isolated process even if cancellation fails.
        let cancel = client.post(format!("http://{addr}{path}/cancel"));
        receive(addr, cancel, token, "application/json", 1 << 20).await
            .map_err(|_| Fault::Blocked("UAR cancellation unresolved"))?;
    }
    result
}

fn parse(id: &str, body: &[u8]) -> Result<Run> {
    let mut run = Run {
        id: id.to_owned(), calls: Vec::new(), results: Vec::new(), answer: String::new(),
        usage: Value::Null, events: 0, bytes: body.len(),
    };
    let mut last = None;
    let mut started = false;
    let mut pending_id = None;
    let mut fields = [None; 3];
    for line in std::str::from_utf8(body).map_err(|_| SSE)?.lines() {
        if line.starts_with(':') {
            continue;
        }
        if !line.is_empty() {
            let (key, value) = line.split_once(':').ok_or(SSE)?;
            let [name, index, data] = &mut fields;
            let slot = match key {
                "event" => name,
                "id" => index,
                "data" => data,
                _ => return Err(SSE),
            };
            if slot.replace(value.trim_start()).is_some() {
                return Err(SSE);
            }
            continue;
        }
        if fields == [None; 3] {
            continue;
        }
        let [Some(name), Some(index), Some(raw)] = std::mem::take(&mut fields) else {
            return Err(SSE);
        };
        let index = index.parse::<u64>().map_err(|_| SSE)?;
        let data: Value = serde_json::from_str(raw).map_err(|_| SSE)?;
        if last.is_some_and(|previous| previous >= index)
            || !run.usage.is_null() || string(&data, "/request_id")? != id
        {
            return Err(SSE);
        }
        last = Some(index);
        run.events += 1;
        match name {
            "agui.stream.start" if !started && string(&data, "/agent_id")? == AGENT => {
                started = true;
            }
            "agui.tool_call.delta" if started && run.calls.len() == run.results.len() => {
                let id = string(&data, "/id")?.to_owned();
                if data.get("call_index") != Some(&json!(0))
                    || pending_id.replace(id.clone()).is_some_and(|prior| prior != id)
                {
                    return Err(SSE);
                }
            }
            "agui.tool_call.complete" if started && run.calls.len() == run.results.len() => {
                let id = string(&data, "/id")?;
                if run.calls.len() >= 2 || pending_id.take().is_some_and(|prior| prior != id) {
                    return Err(SSE);
                }
                run.calls.push(data);
            }
            "agui.tool_result" if run.calls.len() == run.results.len() + 1 => {
                run.results.push(data);
            }
            "agui.message.delta" if started => {
                if run.results.len() == 2 {
                    run.answer.push_str(string(&data, "/delta/text")?);
                }
            }
            "agui.done" if started && run.results.len() == 2 && pending_id.is_none() => {
                run.usage = field(&data, "/usage")?.clone();
                if !run.usage.is_object() {
                    return Err(SSE);
                }
            }
            "agui.stream.start" | "agui.message.delta" | "agui.done" | "agui.cancelled"
            | "agui.error" | "agui.client_tools.requested" | "agui.agent.selected" => return Err(SSE),
            other if other.starts_with("agui.tool") || other.starts_with("agui.subagent") => {
                return Err(SSE);
            }
            _ => {}
        }
    }
    if fields != [None; 3] || run.usage.is_null() {
        return Err(SSE);
    }
    Ok(run)
}
