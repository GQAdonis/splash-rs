//! Bind a fixture ordinal to an upload independently of the response ID.
//! A swapped response must fail even if both generated objects happen to agree.
use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures::{StreamExt, stream::FuturesUnordered};
use serde::Deserialize;
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{FrameType, GenerationEnd, Observation as Event};
use splash_protocol::ConstraintMode;

use super::super::live::{self, Live, Wire};
use super::super::observe::{Request, Snapshot};
use super::{Checks, Context, Fault, MISSING, Observation, Result, TokenTable, watch::Watch, workers};

pub(super) const NATURAL: &str = "non-natural completion in denominator";
pub(super) const ASSOCIATION: &str = "crossed engine association";
pub(super) const KEY: &str = "unexpected schema key";
pub(super) const ACTIVE: &str = "nonboolean active";

const SIZE: usize = 50;
const WIDTH: usize = 4;
const REFERENCE: Fault = Fault::Blocked("missing schema cohort reference");
const INVALID: Fault = Fault::Fail("invalid structured response");
const BOOLEAN: u64 = 1;
const STRING: u64 = 2;

struct Attempt {
    ordinal: usize,
    length: usize,
    response: Result<Wire>,
}

async fn submit(service: &Live<'_>, body: &[u8], ordinal: usize, started: &AtomicUsize) -> Attempt {
    // natural-01 through natural-50 have identical reviewed JSON values.
    // Distinct legal trailing whitespace makes the submission observable
    // in both Reserved and Uploaded without modifying any model input.
    let mut bytes = body.to_vec();
    let length = body.len() + ordinal;
    bytes.resize(length, b' ');
    started.fetch_add(1, Ordering::Relaxed);
    let response = match service.open_bytes(bytes).await {
        Ok(stream) => stream.finish().await,
        Err(fault) => Err(fault),
    };
    Attempt { ordinal, length, response }
}

pub(super) async fn collect(ctx: &Context, table: &TokenTable) -> Result<Observation> {
    let fixture = ctx.fixtures.json("schema.json")?;
    let ids = fixture.pointer("/cohort/requestIds").and_then(Value::as_array).ok_or(REFERENCE)?;
    if ids.len() != SIZE || !ids.iter().enumerate().all(|(index, id)| {
        id.as_str() == Some(format!("natural-{:02}", index + 1).as_str())
    }) {
        return Err(REFERENCE);
    }
    let allowed = fixture.pointer("/cohort/admittedObjects").and_then(Value::as_array)
        .ok_or(REFERENCE)?;
    let body = serde_json::to_vec(fixture.get("request").ok_or(REFERENCE)?)
        .map_err(|_| REFERENCE)?;
    let (guard, observer, child) = Watch::launch(false).await?;
    let mut attempts = Vec::with_capacity(SIZE);
    let started = AtomicUsize::new(0);
    let service = guard.run(ctx, &observer, live::Profile::default(), child, async |service| {
        let mut pending = FuturesUnordered::new();
        for ordinal in 1..=WIDTH {
            pending.push(submit(service, &body, ordinal, &started));
        }
        let mut remaining = WIDTH + 1..=SIZE;
        let mut interrupted = false;
        while let Some(attempt) = pending.next().await {
            // Refill one slot, never retry. On a transport or status failure
            // drain every outstanding submission and retain the missing tail.
            interrupted |= !matches!(&attempt.response, Ok(wire) if wire.status == 200);
            attempts.push(attempt);
            if !interrupted && let Some(ordinal) = remaining.next() {
                pending.push(submit(service, &body, ordinal, &started));
            }
        }
        Ok(service.effective_sha256)
    }).await;
    let submitted = started.into_inner();
    if submitted == 0 {
        return Err(service.err().unwrap_or(MISSING));
    }
    // Include late Stop/Cancel frames and all accounting releases.
    let snapshot = observer.snapshot();
    let mut peak_slots = 0;
    let mut peak_input = 0;
    let mut dispatches = 0;
    if let Ok(snapshot) = &snapshot {
        dispatches = snapshot.dispatches();
        for entry in snapshot.requests.values().flat_map(|request| &request.admission) {
            match entry.state {
                AdmissionState::Acquired { slots } => peak_slots = peak_slots.max(slots),
                AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                    peak_input = peak_input.max(total);
                }
                _ => {}
            }
        }
    }

    let mut observed = 0;
    let mut failed = false;
    let mut blocked = false;
    let mut rows = Vec::with_capacity(attempts.len());
    for attempt in &attempts {
        let status = attempt.response.as_ref().ok().map(|wire| wire.status);
        if status.is_some() {
            observed += 1;
        }
        let interrupted = status == Some(500) && snapshot.as_ref().is_ok_and(|snapshot|
            ingress(snapshot, attempt.length).is_ok_and(|(_, request)| workers::intervened(request)));
        let sample = if interrupted {
            Err(MISSING)
        } else {
            snapshot.as_ref().map_err(|fault| *fault)
                .and_then(|snapshot| observe(attempt, snapshot, table, allowed))
        };
        failed |= matches!(sample, Err(Fault::Fail(_))) || (!interrupted && status.is_some_and(|code| code != 200))
            || matches!(attempt.response, Err(Fault::Fail(_)));
        blocked |= matches!(sample, Err(Fault::Blocked(_)));
        rows.push(json!({
            "ordinal": attempt.ordinal, "length": attempt.length, "status": status,
            "failed": matches!(sample, Err(Fault::Fail(_))),
            "blocked": matches!(sample, Err(Fault::Blocked(_))), "intervened": interrupted,
            "sample": sample.ok(),
        }));
    }
    Ok(Observation {
        attempted: submitted as u64,
        observed,
        data: json!({
            "denominator": SIZE, "unscheduled": SIZE - submitted, "rows": rows,
            "interrupted_in_flight": submitted - attempts.len(),
            "peak_slots": peak_slots, "peak_input_bytes": peak_input, "dispatches": dispatches,
            "failed": failed, "blocked": blocked,
            "shutdown_failed": matches!(service, Err(Fault::Fail(_))),
            "effective_sha256": service.ok(), "snapshot": snapshot.is_ok(),
        }),
    })
}

fn ingress(snapshot: &Snapshot, length: usize) -> Result<(&str, &Request)> {
    let mut seen = snapshot.requests.iter().filter(|(_, request)| {
        request.admission.iter().any(|entry| {
            matches!(entry.state, AdmissionState::Reserved { bytes, .. } if bytes == length)
        })
    });
    let (id, request) = seen.next().ok_or(MISSING)?;
    let uploaded = request.admission.iter().rev().find_map(|entry| match entry.state {
        AdmissionState::Uploaded { bytes } => Some(bytes),
        _ => None,
    });
    if seen.next().is_some() || uploaded != Some(length) {
        return Err(Fault::Fail(ASSOCIATION));
    }
    Ok((id, request))
}

// Deserialize directly from message.content. A Value map alone loses
// duplicate keys. Derived fields reject duplicates even for escaped names.
#[derive(Deserialize)]
struct Answer {
    district: Value,
    active: Value,
}

fn observe(
    attempt: &Attempt, snapshot: &Snapshot, table: &TokenTable, allowed: &[Value],
) -> Result<Value> {
    let wire = attempt.response.as_ref().map_err(|fault| *fault)?;
    let response = wire.success_json()?;
    let wire_id = wire.request_id(snapshot)?;
    let (id, request) = ingress(snapshot, attempt.length)?;
    if workers::intervened(request) {
        return Err(Fault::Fail("structured response accepted after validation interruption"));
    }
    let association = snapshot.request(&wire_id)?.engine_id()?;
    let done = request.done()?;
    let committed = request.committed()?;
    let visible = table.visible(&committed)?;
    let gateway = u128::from_str_radix(id, 16).map_err(|_| INVALID)?;
    let mut projection = request.core.iter().filter_map(|(_, event)| match event {
        Event::Projected { end, matched_stop, cut_in_call, reasoning_tokens } =>
            Some((*end, *matched_stop, *cut_in_call, *reasoning_tokens)),
        _ => None,
    });
    let (end, matched, cut, reasoning) = projection.next().ok_or(MISSING)?;
    if projection.next().is_some() {
        return Err(INVALID);
    }
    let [choice] = response.get("choices").and_then(Value::as_array).ok_or(INVALID)?.as_slice()
        else { return Err(INVALID) };
    let message = choice.get("message").ok_or(INVALID)?;
    let content = message.get("content").and_then(Value::as_str).ok_or(INVALID)?;
    let object: Value = serde_json::from_str(content).map_err(|_| INVALID)?;
    let fields = object.as_object().ok_or(INVALID)?;
    let answer: Answer = serde_json::from_str(content).map_err(|_| INVALID)?;
    let active_kind = match answer.active {
        Value::Bool(_) => BOOLEAN,
        Value::String(_) => STRING,
        _ => 0,
    };
    let district = allowed.iter().any(|entry| entry.get("district") == Some(&answer.district));
    let validated = matches!(request.validation_inputs.as_slice(),
        [(_, value)] if value.as_bytes() == visible);
    let worker = workers::read(id, request)?;
    let no_calls = message.get("tool_calls").is_none_or(|calls| {
        calls.is_null() || calls.as_array().is_some_and(Vec::is_empty)
    }) && message.get("function_call").is_none_or(Value::is_null);
    Ok(json!({
        "gateway_high": (gateway >> 64) as u64, "gateway_low": gateway as u64,
        "id_equal": id == wire_id, "frame": done.request_id, "association": association,
        "native_reason": done.reason, "bounded": done.bounded, "commits": committed.len(),
        "mask": request.sent()?.constraint == ConstraintMode::TokenMask,
        "mask_requests": request.count(FrameType::MaskRequest),
        "mask_replies": request.count(FrameType::MaskResponse),
        "stops": request.count(FrameType::Stop), "cancels": request.count(FrameType::Cancel),
        "natural": end == GenerationEnd::Natural, "matched": matched, "cut": cut,
        "reasoning": reasoning, "no_calls": no_calls,
        "wire_stop": choice.get("finish_reason").and_then(Value::as_str) == Some("stop"),
        "bytes_equal": visible == content.as_bytes(), "validated": validated, "worker": worker,
        "fields": fields.len(), "district_allowed": district, "active_kind": active_kind,
    }))
}

fn number(data: &Value, field: &str) -> Result<u64> {
    data.get(field).and_then(Value::as_u64).ok_or(MISSING)
}

fn flag(data: &Value, field: &str) -> Result<bool> {
    data.get(field).and_then(Value::as_bool).ok_or(MISSING)
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let rows = data.get("rows").and_then(Value::as_array).ok_or(MISSING)?;
    checks.require(!flag(data, "shutdown_failed")?, "schema daemon shutdown or charge leak")?;
    checks.require(!flag(data, "failed")?, "failed schema exchange or malformed object")?;
    checks.witness(flag(data, "snapshot")? && data.get("effective_sha256")
        .and_then(Value::as_array).is_some_and(|hash| hash.len() == 32),
        "missing cohort snapshot or settings")?;
    checks.witness(rows.len() == SIZE && number(data, "denominator")? == SIZE as u64
        && number(data, "unscheduled")? == 0 && number(data, "interrupted_in_flight")? == 0,
        "incomplete schema schedule")?;
    checks.witness(!flag(data, "blocked")?, "incomplete schema exchange evidence")?;
    checks.require(number(data, "dispatches")? == SIZE as u64, "wrong schema dispatch count")?;
    checks.require(number(data, "peak_slots")? == WIDTH as u64, "wrong observed schema width")?;
    let mut ordinals = HashSet::new();
    let mut gateway_ids = HashSet::new();
    let mut native_ids = HashSet::new();
    for row in rows {
        let ordinal = number(row, "ordinal")?;
        let sample = row.get("sample").ok_or(MISSING)?;
        let worker = sample.get("worker").ok_or(MISSING)?;
        checks.witness((1..workers::MEMORY).contains(&number(worker, "peak")?)
            && number(worker, "worker_ns")? <= 15_000_000_000
            && number(worker, "release_ns")? <= 2_000_000_000,
            "incomplete cohort validation process coverage")?;
        let gateway = (number(sample, "gateway_high")?, number(sample, "gateway_low")?);
        let frame = number(sample, "frame")?;
        checks.require((1..=SIZE as u64).contains(&ordinal) && ordinals.insert(ordinal)
            && gateway_ids.insert(gateway) && native_ids.insert(frame),
            "missing or duplicated schema identity")?;
        checks.require(frame == number(sample, "association")? && flag(sample, "id_equal")?,
            ASSOCIATION)?;
        checks.require(number(row, "status")? == 200 && number(sample, "native_reason")? == 0
            && !flag(sample, "bounded")? && flag(sample, "wire_stop")?
            && flag(sample, "natural")? && !flag(sample, "matched")? && !flag(sample, "cut")?
            && flag(sample, "no_calls")? && number(sample, "stops")? == 0
            && number(sample, "cancels")? == 0, NATURAL)?;
        checks.require(flag(sample, "mask")? && number(sample, "mask_requests")? > 0
            && number(sample, "mask_requests")? == number(sample, "mask_replies")?,
            "missing request-local mask exchange")?;
        checks.require(flag(sample, "bytes_equal")? && flag(sample, "validated")?
            && number(sample, "commits")? > 0 && number(sample, "reasoning")? == 0,
            "wire or validation bytes differ from native commits")?;
        checks.require(number(sample, "fields")? == 2, KEY)?;
        checks.require(number(sample, "active_kind")? == BOOLEAN, ACTIVE)?;
        checks.require(flag(sample, "district_allowed")?, "district outside reviewed enum")?;
    }
    Ok(())
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let rows = data.get_mut("rows").and_then(Value::as_array_mut).ok_or(MISSING)?;
    let [first, second, ..] = rows.as_mut_slice() else { return Err(MISSING) };
    let sample = first.get_mut("sample").ok_or(MISSING)?;
    match reason {
        NATURAL if !flag(sample, "matched")? => {
            *sample.get_mut("matched").ok_or(MISSING)? = Value::Bool(true);
        }
        ASSOCIATION => {
            let other = second.pointer_mut("/sample/association").ok_or(MISSING)?;
            let association = sample.get_mut("association").ok_or(MISSING)?;
            if *association == *other {
                return Err(MISSING);
            }
            std::mem::swap(association, other);
        }
        KEY if number(sample, "fields")? == 2 => {
            *sample.get_mut("fields").ok_or(MISSING)? = json!(3);
        }
        ACTIVE if number(sample, "active_kind")? == BOOLEAN => {
            *sample.get_mut("active_kind").ok_or(MISSING)? = json!(STRING);
        }
        _ => return Err(MISSING),
    }
    Ok(())
}
