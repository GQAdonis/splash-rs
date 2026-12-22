//! Classify every event, including any after a terminal marker. The common
//! Wire::request_id binds all non-error IDs to this exchange and admission.
use serde_json::{Value, json};

use super::super::live::Wire;
use super::{Checks, Fault, RECORD, Result, flag, number};

pub(super) const START: u64 = 1;
pub(super) const DELTA: u64 = 2;
const FINISH: u64 = 3;
const USAGE: u64 = 4;
pub(super) const DONE: u64 = 5;
pub(super) const ERROR: u64 = 6;
const INVALID: Fault = Fault::Fail("invalid chat response envelope");

pub(super) fn start(value: &Value) -> bool {
    value.get("choices") == Some(&json!([{
        "index": 0, "delta": {"role": "assistant", "content": ""}, "finish_reason": null
    }]))
}

fn error(value: &Value) -> Value {
    let retry = number(value, "retry_after_seconds");
    let classified = value.get("type").and_then(Value::as_str) == Some("server_error")
        && value.get("code").and_then(Value::as_str) == Some("engine_recovering")
        && value.get("message").and_then(Value::as_str)
            == Some("engine is recovering; retry shortly")
        && retry.is_some_and(|n| (1..=59).contains(&n))
        && value.get("engine_code").is_none() && value.get("retryable").is_none()
        && value.as_object().is_some_and(|fields| fields.len() == 4);
    json!({"kind": ERROR, "classified": classified, "retry_seconds": retry})
}

fn finish(value: &Value) -> Result<u8> {
    match value.get("finish_reason").and_then(Value::as_str) {
        Some("stop") => Ok(0),
        Some("length") => Ok(1),
        _ => Err(INVALID),
    }
}

fn identity(value: &Value, model: &str, stream: bool) -> Result<u64> {
    let kind = if stream { "chat.completion.chunk" } else { "chat.completion" };
    if value.get("object").and_then(Value::as_str) != Some(kind)
        || value.get("model").and_then(Value::as_str) != Some(model)
    {
        return Err(INVALID);
    }
    number(value, "created").ok_or(INVALID)
}

fn capture_usage(value: &Value) -> Result<Value> {
    let usage = value.get("usage").ok_or(INVALID)?;
    let metrics = value.get("metrics").ok_or(INVALID)?;
    let latency = metrics.get("request_latency").and_then(Value::as_object).ok_or(INVALID)?;
    let nonnegative = latency.values().all(|v| v.as_f64().is_some_and(|n| n >= 0.0))
        && ["start_to_first_token_ms", "first_token_to_done_ms", "wall_ms"]
            .iter().all(|key| latency.contains_key(*key));
    Ok(json!({
        "prompt": number(usage, "prompt_tokens"),
        "completion": number(usage, "completion_tokens"),
        "total": number(usage, "total_tokens"),
        "cached": usage.pointer("/prompt_tokens_details/cached_tokens").and_then(Value::as_u64),
        "reasoning": usage.pointer("/completion_tokens_details/reasoning_tokens")
            .and_then(Value::as_u64),
        "latency": nonnegative,
        "prefill": metrics.pointer("/prefill/tokens").and_then(Value::as_u64),
        "matched": metrics.pointer("/cache/matched_tokens").and_then(Value::as_u64),
        "speculation": metrics.get("speculation").is_some(),
        "drafted": metrics.pointer("/speculation/drafted_tokens").and_then(Value::as_u64),
        "accepted": metrics.pointer("/speculation/accepted_draft_tokens").and_then(Value::as_u64)
    }))
}

fn timings(value: &Value) -> Result<Value> {
    let Some(fields) = value.get("timings").and_then(Value::as_object) else {
        return Ok(Value::Null);
    };
    let mut result = json!({
        "nonnegative": fields.values().all(|v| v.as_f64().is_some_and(|n| n >= 0.0))
            && ["prompt_ms", "predicted_ms", "prompt_per_second"].iter()
                .all(|key| fields.contains_key(*key))
    });
    for key in [
        "prompt_n", "predicted_n", "cache_n", "draft_n", "draft_n_accepted",
        "prefill_micros", "decode_micros", "wall_micros",
    ] {
        if let Some(v) = fields.get(key) {
            result.as_object_mut().ok_or(RECORD)?.insert(key.into(), json!(v.as_u64()));
        }
    }
    Ok(result)
}

fn choice(value: &Value) -> Result<&Value> {
    let [single] = value.get("choices").and_then(Value::as_array).ok_or(INVALID)?.as_slice() else {
        return Err(INVALID);
    };
    if number(single, "index") != Some(0) {
        return Err(INVALID);
    }
    Ok(single)
}

pub(super) fn read(wire: &Wire, stream: bool, model: &str) -> Result<Value> {
    if !stream {
        let reply = wire.success_json()?;
        identity(&reply, model, false)?;
        let item = choice(&reply)?;
        if item.pointer("/message/role").and_then(Value::as_str) != Some("assistant")
            || reply.get("error").is_some()
        {
            return Err(INVALID);
        }
        return Ok(json!({
            "finish": finish(item)?, "timings": timings(&reply)?, "usage": capture_usage(&reply)?,
            "content": item.pointer("/message/content").and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty()),
            "reasoning": item.pointer("/message/reasoning_content").and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        }));
    }
    let mut created = None;
    let mut events = Vec::new();
    let mut usage = None;
    let mut reason = None;
    let mut timing = None;
    let mut content = false;
    let mut reasoning = false;
    let mut previous = wire.headers_at;
    for event in wire.events()? {
        if event.at < previous || wire.finished.is_none_or(|end| event.at > end) {
            return Err(INVALID);
        }
        previous = event.at;
        let Some(value) = event.data else {
            events.push(json!({"kind": DONE}));
            continue;
        };
        if let Some(failure) = value.get("error") {
            if value.as_object().is_none_or(|fields| fields.len() != 1) {
                return Err(INVALID);
            }
            events.push(error(failure));
            continue;
        }
        let timestamp = identity(&value, model, true)?;
        if created.replace(timestamp).is_some_and(|old| old != timestamp) {
            return Err(INVALID);
        }
        if value.get("usage").is_some() || value.get("metrics").is_some() {
            if value.get("choices") != Some(&json!([])) || value.get("timings").is_some() {
                return Err(INVALID);
            }
            usage = Some(capture_usage(&value)?);
            events.push(json!({"kind": USAGE}));
            continue;
        }
        let item = choice(&value)?;
        let delta = item.get("delta").and_then(Value::as_object).ok_or(INVALID)?;
        if !item.get("finish_reason").ok_or(INVALID)?.is_null() {
            if !delta.is_empty() {
                return Err(INVALID);
            }
            reason = Some(finish(item)?);
            timing = Some(timings(&value)?);
            events.push(json!({"kind": FINISH}));
        } else if value.get("timings").is_some() {
            return Err(INVALID);
        } else if start(&value) {
            events.push(json!({"kind": START}));
        } else if !delta.is_empty() {
            let part = |key: &str| delta.get(key).and_then(Value::as_str).is_some_and(|s| !s.is_empty());
            if delta.len() != 1 || !(part("content") || part("reasoning_content")) {
                return Err(INVALID);
            }
            content |= part("content");
            reasoning |= part("reasoning_content");
            events.push(json!({"kind": DELTA}));
        }
    }
    Ok(json!({
        "events": events, "finish": reason, "timings": timing, "usage": usage,
        "content": content, "reasoning": reasoning
    }))
}

pub(super) fn kinds(response: &Value) -> Result<Vec<u64>> {
    response.get("events").and_then(Value::as_array).ok_or(RECORD)?
        .iter().map(|item| number(item, "kind").ok_or(RECORD)).collect()
}

pub(super) fn compare(
    response: &Value, stream: bool, usage: bool, checks: &mut Checks,
) -> Result<()> {
    if stream {
        let sequence = kinds(response)?;
        let suffix: &[u64] = if usage { &[FINISH, USAGE, DONE] } else { &[FINISH, DONE] };
        let deltas = sequence.strip_prefix(&[START]).and_then(|rest| rest.strip_suffix(suffix));
        checks.require(deltas.is_some_and(|items| !items.is_empty()
            && items.iter().all(|&item| item == DELTA)), "wrong wire event sequence")?;
    }
    checks.require(flag(response, "content") || flag(response, "reasoning"),
        "empty wire completion")?;
    checks.require(response.get("usage").is_some_and(Value::is_object) == usage,
        "wrong wire usage presence")
}
