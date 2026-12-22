//! SCHEMA-1 policy, interrupted answers and native masks, outside the fifty.
mod egress;
mod masks;

use serde::Deserialize;
use serde_json::{Value, json};
use splash_core::{FrameType, GenerationEnd, Observation};
use splash_protocol::ConstraintMode;

use super::super::live::{self, Live};
use super::super::observe::Request;
use super::super::{Checks, Context, Fault, Result};
use super::{TokenTable, watch::Watch, workers};

const FIXTURE: Fault = Fault::Blocked("missing schema policy reference");
const INVALID: Fault = Fault::Fail("invalid schema policy response");
const MISSING: Fault = Fault::Blocked("missing schema policy observation");

fn text<'a>(value: &'a Value, path: &str) -> Result<&'a str> {
    value.pointer(path).and_then(Value::as_str).ok_or(INVALID)
}

fn number(value: &Value, path: &str) -> Result<u64> {
    value.pointer(path).and_then(Value::as_u64).ok_or(MISSING)
}

fn flag(value: &Value, path: &str) -> bool {
    value.pointer(path).and_then(Value::as_bool) == Some(true)
}

fn replace(body: &mut Value, path: &str, new: Value) -> Result<()> {
    *body.pointer_mut(path).ok_or(FIXTURE)? = new;
    Ok(())
}

fn body_for(base: &Value, case: &Value) -> Result<Value> {
    let mut body = base.clone();
    for field in ["schema", "strict"] {
        if let Some(value) = case.get(field) {
            replace(&mut body, &format!("/response_format/json_schema/{field}"), value.clone())?;
        }
    }
    let fields = body.as_object_mut().ok_or(FIXTURE)?;
    if let Some(tool) = case.get("tool") {
        fields.remove("response_format").ok_or(FIXTURE)?;
        fields.insert("tools".into(), json!([tool]));
    }
    for field in ["ignore_eos", "tool_choice", "max_completion_tokens", "stop"] {
        if let Some(value) = case.get(field) {
            fields.insert(field.into(), value.clone());
        }
    }
    Ok(body)
}

pub(super) async fn collect(ctx: &Context, table: &TokenTable) -> Result<Value> {
    let reference = ctx.fixtures.json("schema.json")?;
    let base = reference.get("request").ok_or(FIXTURE)?;
    let cases = reference.pointer("/policyOutsideCohort/cases").and_then(Value::as_array)
        .filter(|rows| rows.len() == 8).ok_or(FIXTURE)?;
    let branch = reference.get("branch").ok_or(FIXTURE)?;
    let start = egress::now()?;
    let (guard, observer, child) = Watch::launch(true).await?;
    let outcome = guard.run(ctx, &observer, live::Profile::default(), child, async |live| {
        let mut rows = Vec::with_capacity(cases.len());
        for (index, case) in cases.iter().enumerate() {
            let body = body_for(base, case)?;
            let (status, response, request) = submit(live, &body).await?;
            let detail = match index {
                0..=3 => {
                    let field = if index == 3 { "ignore_eos" } else { "response_format" };
                    json!({
                        "field": text(&response, "/error/param")? == field,
                        "prepared":request.renders.len(),
                        "submissions":request.core.iter().filter(|(_, event)| {
                            matches!(event, Observation::Submitted { .. })
                        }).count(),
                    })
                }
                4..=7 => outcome_for(index, &response, &request, table)?,
                _ => return Err(FIXTURE),
            };
            rows.push(json!({
                "status":status, "dispatches":request.count(FrameType::Request), "detail":detail,
            }));
        }
        let masks = masks::collect(live, base, branch, table).await?;
        Ok(json!({
            "configuration":live.effective_sha256, "rows":rows, "masks":masks,
            "dispatches":live.observer.snapshot()?.dispatches(),
        }))
    }).await;
    let coverage = egress::monitor(ctx, start).await;
    if let Err(fault @ Fault::Fail(_)) = &coverage {
        return Err(*fault);
    }
    let mut data = outcome?;
    data.as_object_mut().ok_or(MISSING)?.insert("network".into(), coverage.unwrap_or(Value::Null));
    Ok(data)
}

async fn submit(live: &Live<'_>, body: &Value) -> Result<(u16, Value, Request)> {
    let wire = live.chat(body).await?;
    let snapshot = live.observer.snapshot()?;
    let id = wire.request_id(&snapshot)?;
    let request = snapshot.request(&id)?;
    if workers::intervened(request) {
        return Err(if wire.status == 500 { MISSING } else { INVALID });
    }
    if wire.status == 200 && (request.sent()?.constraint != ConstraintMode::TokenMask
        || request.count(FrameType::MaskResponse) == 0)
    {
        return Err(Fault::Fail("policy generation bypassed masks"));
    }
    Ok((wire.status, wire.json()?, request.clone()))
}

// The required property may repeat integer values. Uniqueness is the
// unsupported assertion in both of these admitted policy cases.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ids {
    ids: Vec<Value>,
}

fn integers(raw: &str) -> bool {
    raw.trim_start().starts_with('{') && serde_json::from_str::<Ids>(raw).is_ok_and(|item| {
        item.ids.iter().all(|v| v.is_i64() || v.is_u64())
    })
}

fn calls(message: &Value) -> Result<&[Value]> {
    match message.get("tool_calls") {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(items)) => Ok(items),
        _ => Err(INVALID),
    }
}

fn outcome_for(index: usize, response: &Value, request: &Request, table: &TokenTable) -> Result<Value> {
    let done = request.done()?;
    let tokens = request.committed()?;
    let mut projections = request.core.iter().filter_map(|(_, event)| match event {
        Observation::Projected { end, matched_stop, .. } => Some((*end, *matched_stop)),
        _ => None,
    });
    let (end, matched) = projections.next().ok_or(MISSING)?;
    if projections.next().is_some() || request.count(FrameType::Cancel) != 0 {
        return Err(INVALID);
    }
    let finish = text(response, "/choices/0/finish_reason")?;
    let message = response.pointer("/choices/0/message").ok_or(INVALID)?;
    let tools = calls(message)?;
    let content = message.get("content").and_then(Value::as_str).unwrap_or_default();
    let stops = request.count(FrameType::Stop);
    let natural = end == GenerationEnd::Natural && !matched && stops == 0 && done.reason == 0;
    let mut range = None;
    let correct = match index {
        4 => natural && finish == "stop" && tools.is_empty() && integers(content)
            && table.visible(&tokens)? == content.as_bytes()
            && matches!(request.validation_inputs.as_slice(), [(_, value)] if value.as_ref() == content),
        5 => natural && finish == "tool_calls" && !tools.is_empty()
            && request.validation_inputs.is_empty()
            && tools.iter().all(|call| {
                text(call, "/function/name") == Ok("record_ids")
                    && text(call, "/function/arguments").is_ok_and(integers)
            }),
        6 => done.reason == 1 && end == GenerationEnd::Length && !matched && stops == 0
            && finish == "length" && tokens.len() == 1 && tools.is_empty()
            && request.validation_inputs.is_empty(),
        7 => {
            // The final brace may never be committed. Identify the actual
            // byte interval in the still open object, including a split key.
            let bytes = table.visible(&tokens)?;
            let key = b"\"district";
            let start = bytes.windows(key.len()).position(|s| s == key)
                .ok_or(Fault::Blocked("district stop did not activate"))? + 1;
            let through = start + key.len() - 1;
            let prefix = bytes.get(..start).ok_or(INVALID)?;
            let observed: String = request.decoded.iter().map(|(_, s)| s.as_ref()).collect();
            range = Some([start, through]);
            prefix.trim_ascii_start().starts_with(b"{") && !prefix.contains(&b'}')
                && bytes.starts_with(observed.as_bytes()) && observed.len() >= through
                && prefix == content.as_bytes() && finish == "stop" && tools.is_empty()
                && matched && end == GenerationEnd::Stopped && done.reason == 0
                && request.validation_inputs.is_empty()
        }
        _ => return Err(FIXTURE),
    };
    Ok(json!({
        "correct":correct, "request":done.request_id, "reason":done.reason, "matched":matched,
        "range":range, "stops":stops, "wire_stop":finish == "stop", "tokens":tokens.len(),
        "eligible":natural && finish == "stop" && tools.is_empty(),
    }))
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let rows = data.get("rows").and_then(Value::as_array).ok_or(MISSING)?;
    checks.require(rows.len() == 8 && number(data, "/dispatches")? == 6, "policy denominator")?;
    for (index, row) in rows.iter().enumerate() {
        if index < 4 {
            checks.require(number(row, "/status")? == 400 && flag(row, "/detail/field")
                && number(row, "/detail/prepared")? == 0 && number(row, "/detail/submissions")? == 0
                && number(row, "/dispatches")? == 0, "schema policy rejection before dispatch")?;
        } else {
            checks.require(number(row, "/status")? == 200 && number(row, "/dispatches")? == 1
                && flag(row, "/detail/correct"), "schema policy enforcement")?;
        }
    }
    checks.require(data.pointer("/rows/6/detail/eligible") == Some(&Value::Bool(false))
        && data.pointer("/rows/7/detail/eligible") == Some(&Value::Bool(false))
        && flag(data, "/rows/7/detail/matched") && flag(data, "/rows/7/detail/wire_stop")
        && number(data, "/rows/7/detail/range/0")?.checked_add(8)
            == Some(number(data, "/rows/7/detail/range/1")?),
        "interruption counted as a complete object")?;
    masks::compare(data.get("masks").ok_or(MISSING)?, checks)?;
    checks.require(number(data, "/network/attempts")? == 0, "external schema fetch attempted")?;
    checks.witness(number(data, "/network/lost")? == 0, "incomplete schema network coverage")
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    masks::mutate(data.get_mut("masks").ok_or(MISSING)?, reason)
}
