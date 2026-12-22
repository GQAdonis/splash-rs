//! TOOL-1, p2a-chat-semantics/chat-turns, binding 2 (474b8271).
//! Compare the live client with the frozen tokenizer, call and replay
//! tables. A well-formed argument for the other call must still fail.
mod replay;
mod wire;

use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{FrameType, Observation as EngineObservation};
use splash_protocol::ConstraintMode;

use super::live::{self, Live};
use super::observe::{Observer, Request};
use super::{Checks, Context, Fault, Observation, Result};
use replay::Reference;
use wire::Turn;

const INVALID: Fault = Fault::Fail("malformed live tool response");
const REFERENCE: Fault = Fault::Blocked("missing reviewed tool reference");
const TARGET: Fault = Fault::Blocked("missing tool control target");
const RESULT: &str = "misbound tool result";
const CROSSED: &str = "crossed compatibility fragments";
const TYPE: &str = "wrong argument type";
const CORRUPT: &str = "corrupted split argument";
const FINISH: &str = "wrong live call finish";

const VARIANTS: [&str; 10] = [
    "parallel", "auto", "none", "required", "named", "unknown", "parallelOff",
    "strictWeather", "cutoff", "replay",
];

fn array<'a>(value: &'a Value, path: &str) -> Result<&'a [Value]> {
    value.pointer(path).and_then(Value::as_array).map(Vec::as_slice).ok_or(INVALID)
}

fn string<'a>(value: &'a Value, path: &str) -> Result<&'a str> {
    value.pointer(path).and_then(Value::as_str).ok_or(INVALID)
}

fn flag(item: &Value, path: &str) -> bool {
    item.pointer(path).and_then(Value::as_bool) == Some(true)
}

struct Inputs {
    index: Value,
    places: Vec<Value>,
    weather: Value,
}

impl Inputs {
    fn load(ctx: &Context) -> Result<Self> {
        let index = ctx.fixtures.json("tokenizer/index.json")?;
        let manifest = ctx.fixtures.json("fixture-manifest.json")?;
        let weather = manifest.pointer("/cases/TOOL-1/args/lookup_weather").ok_or(REFERENCE)?.clone();
        let expected = ctx.fixtures.json("tool-expected.json")?;
        let places = array(&expected, "/indexedCalls")?.iter()
            .map(|call| call.get("arguments").cloned().ok_or(REFERENCE))
            .collect::<Result<Vec<_>>>()?;
        if places.len() != 2 || places.first() != manifest.pointer("/cases/TOOL-1/args/lookup_place")
            || array(&index, "/TOOL-1")?.len() != VARIANTS.len()
            || array(&index, "/use/modes")?.len() != 2
        {
            return Err(REFERENCE);
        }
        Ok(Self { index, places, weather })
    }

    fn row(&self, name: &str, streamed: bool) -> Result<(Value, Option<Reference>)> {
        let rows = array(&self.index, "/TOOL-1")?;
        let row = rows.iter().find(|row| string(row, "/id") == Ok(name)).ok_or(REFERENCE)?;
        let mut body = row.get("request").cloned().ok_or(REFERENCE)?;
        let mode = array(&self.index, "/use/modes")?.get(usize::from(streamed))
            .and_then(Value::as_object).ok_or(REFERENCE)?;
        if mode.get("stream").and_then(Value::as_bool) != Some(streamed) {
            return Err(REFERENCE);
        }
        body.as_object_mut().ok_or(REFERENCE)?.extend(mode.clone());
        let reference = match row.get("render") {
            Some(Value::Null) if name == "unknown" => None,
            Some(Value::String(key)) => Some(Reference::load(&self.index, key)?),
            _ => return Err(REFERENCE),
        };
        Ok((body, reference))
    }

    fn calls(&self, turn: &Turn, variant: &str) -> Result<Value> {
        let mut valid = true;
        let mut places = Vec::new();
        let mut days_type = None;
        let mut complete = 0;
        for call in &turn.calls {
            let args = serde_json::from_str::<Value>(&call.arguments);
            if variant == "cutoff" {
                complete += usize::from(args.is_ok_and(|v| v.is_object()));
                continue;
            }
            let args = args.map_err(|_| INVALID)?;
            complete += 1;
            if variant == "strictWeather" {
                valid &= call.name == "lookup_weather" && args == self.weather;
                days_type = Some(match args.get("days") {
                    Some(value) if value.is_u64() => 1,
                    Some(Value::String(_)) => 2,
                    _ => 0,
                });
            } else {
                let place = self.places.iter().position(|value| value == &args);
                valid &= call.name == "lookup_place" && place.is_some()
                    && (matches!(variant, "parallel" | "parallelOff") || place == Some(0));
                places.push(place);
            }
        }
        let split = turn.split.map(|split| {
            let value = turn.calls.get(split.slot)
                .and_then(|call| serde_json::from_str::<Value>(&call.arguments).ok());
            json!({
                "event": split.event, "slot": split.slot, "reads": split.reads,
                "exact": value.as_ref() == self.places.get(1),
                "replacement": value.as_ref().and_then(|v| v.get("place"))
                    .and_then(Value::as_str).is_some_and(|s| s.contains('\u{fffd}'))
            })
        });
        Ok(json!({
            "count": turn.calls.len(), "complete": complete, "valid": valid, "places": places,
            "days_type": days_type, "split": split, "fragments": turn.fragments,
            "finish": match turn.finish.as_deref() {
                Some("stop") => 0, Some("tool_calls") => 1, Some("length") => 2, _ => 3
            }
        }))
    }
}

fn render(request: &Request, expected: &Reference) -> Result<Value> {
    let [render] = request.renders.as_slice() else {
        return Err(Fault::Blocked("missing unique tool render"));
    };
    let sent = request.sent()?;
    let frame = request.frames.iter().find(|f| f.kind == FrameType::Request).ok_or(INVALID)?;
    let done = request.done()?;
    Ok(json!({
        "bytes": render.text == expected.text, "tokens": render.prompt.tokens == expected.ids,
        "sent": sent.prompt_tokens == expected.ids, "before": render.at <= frame.at,
        "greedy": sent.sampling.temperature == 0.0, "budget": sent.max_output_tokens,
        "native_reason": done.reason, "generated": done.completion_tokens,
        "constrained": sent.constraint == ConstraintMode::TokenMask,
        "masks": request.count(FrameType::MaskResponse)
    }))
}

fn cutoff(request: &Request, turn: &Turn, streamed: bool) -> Result<Value> {
    let decoded: String = request.decoded.iter().map(|(_, part)| part.as_ref()).collect();
    let partial = decoded.split_once("<parameter=place>").is_some_and(|(prefix, value)| {
        prefix.contains("<tool_call>") && prefix.contains("<function=lookup_place>")
            && !value.trim().is_empty() && !value.contains('<')
    });
    let pending = match turn.calls.as_slice() {
        [call] if streamed => call.name == "lookup_place"
            && call.arguments.starts_with('{') && !call.arguments.ends_with('}'),
        [] => true,
        _ => false,
    };
    let cut = request.core.iter().any(|(_, event)| matches!(
        event, EngineObservation::Projected { cut_in_call: true, matched_stop: false, .. }
    ));
    Ok(json!({
        "partial": partial, "pending": pending, "cut": cut,
        "tokens": request.committed()?.len()
    }))
}

async fn exchange(
    live: &Live<'_>, inputs: &Inputs, variant: &str, streamed: bool,
    body: &Value, expected: Option<&Reference>,
) -> Result<(Value, Turn)> {
    let (wire, turn) = wire::receive(live, body, streamed, variant == "parallel").await?;
    let snapshot = live.observer.snapshot()?;
    let id = wire.request_id(&snapshot)?;
    let request = snapshot.request(&id)?;
    let mut row = json!({
        "streamed": streamed, "status": wire.status, "dispatches": request.count(FrameType::Request)
    });
    if let Some(expected) = expected && wire.status == 200 {
        let fields = row.as_object_mut().ok_or(INVALID)?;
        fields.insert("render".into(), render(request, expected)?);
        fields.insert("calls".into(), inputs.calls(&turn, variant)?);
        if variant == "cutoff" {
            fields.insert("cutoff".into(), cutoff(request, &turn, streamed)?);
        }
    }
    Ok((row, turn))
}

async fn mode(
    live: &Live<'_>, inputs: &Inputs, streamed: bool, rows: &mut Vec<Value>,
) -> Result<()> {
    let mut parallel = None;
    for variant in VARIANTS {
        let (body, expected) = inputs.row(variant, streamed)?;
        let (row, turn) = exchange(live, inputs, variant, streamed, &body, expected.as_ref()).await?;
        let result = compare_row(&row, variant, streamed, &mut Checks::default());
        rows.push(row);
        result?;
        if variant == "parallel" {
            parallel = Some(turn);
        }
    }
    let replay = replay::live_pair(
        &inputs.index, inputs.row("replay", streamed)?.0,
        parallel.as_ref().ok_or(INVALID)?, &inputs.places,
    )?;
    let (mut row, _) = exchange(
        live, inputs, "follow_up", streamed, &replay.request, Some(&replay.reference),
    ).await?;
    row.as_object_mut().ok_or(INVALID)?.insert("ledger".into(), replay.ledger);
    let result = compare_row(&row, "follow_up", streamed, &mut Checks::default());
    rows.push(row);
    result
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let inputs = Inputs::load(ctx)?;
    let observer = Observer::new();
    let (effective, sets, failure) = live::with_daemon(ctx, observer.clone(), async |live| {
        let mut sets = Vec::new();
        for streamed in [false, true] {
            let mut rows = Vec::new();
            let result = mode(live, &inputs, streamed, &mut rows).await;
            sets.push(rows);
            if let Err(fault) = result {
                return Ok((live.effective_sha256, sets, Some(fault)));
            }
        }
        Ok((live.effective_sha256, sets, None))
    }).await?;
    let snapshot = observer.snapshot()?;
    let mut peak_slots = 0;
    let mut peak_input = 0;
    for event in snapshot.requests.values().flat_map(|request| &request.admission) {
        match event.state {
            AdmissionState::Acquired { slots } => peak_slots = peak_slots.max(slots),
            AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                peak_input = peak_input.max(total);
            }
            _ => {}
        }
    }
    // Preserve the two live sets even if the last decoder operation fails.
    let compatibility = match failure {
        None => match wire::compatibility(ctx).await {
            Ok(record) => record,
            Err(Fault::Fail(_)) => json!({"rejected": true}),
            Err(Fault::Blocked(_)) => Value::Null,
        },
        Some(_) => Value::Null,
    };
    let observed = sets.iter().filter(|rows| rows.len() == VARIANTS.len() + 1).count();
    Ok(Observation {
        attempted: sets.len() as u64,
        observed: observed as u64,
        data: json!({
            "denominator": 2, "effective_sha256": effective, "sets": sets,
            "blocked": matches!(failure, Some(Fault::Blocked(_))),
            "failed": matches!(failure, Some(Fault::Fail(_))),
            "dispatches": snapshot.dispatches(), "released": true,
            "peak_slots": peak_slots, "peak_input_bytes": peak_input,
            "compatibility": compatibility
        }),
    })
}

fn number(value: &Value, path: &str) -> Result<u64> {
    value.pointer(path).and_then(Value::as_u64).ok_or(INVALID)
}

fn check_split(calls: &Value, checks: &mut Checks) -> Result<()> {
    checks.witness(calls.get("split").is_some_and(Value::is_object), "missing live byte split")?;
    let slot = number(calls, "/split/slot")?;
    let seq = number(calls, "/split/event")?;
    let [first, second] = array(calls, "/split/reads")? else { return Err(INVALID) };
    let linked = array(calls, "/fragments")?.iter().any(|fragment| {
        number(fragment, "/0") == Ok(seq) && number(fragment, "/1") == Ok(slot)
    });
    checks.witness(linked && first.as_u64().is_some_and(|n| n > 0 && n.checked_add(1) == second.as_u64()),
        "missing adjacent argument reads")?;
    checks.require(
        flag(calls, "/split/exact") && !flag(calls, "/split/replacement")
            && number(calls, &format!("/places/{slot}")) == Ok(1),
        CORRUPT,
    )
}

fn check_choices(calls: &Value, variant: &str, streamed: bool, checks: &mut Checks) -> Result<()> {
    let count = number(calls, "/count")?;
    let finish = number(calls, "/finish")?;
    if variant == "parallel" && streamed {
        check_split(calls, checks)?;
    }
    let allowed = match variant {
        "parallel" => {
            let places = array(calls, "/places")?;
            count == 2 && places.contains(&json!(0)) && places.contains(&json!(1))
        }
        "auto" => true,
        "none" | "replay" | "follow_up" => count == 0,
        "required" => count > 0,
        "parallelOff" => count <= 1,
        "named" | "strictWeather" => count == 1,
        _ => return Err(REFERENCE),
    };
    checks.require(allowed && number(calls, "/complete")? == count, "wrong live call selection")?;
    if variant == "strictWeather" {
        checks.require(number(calls, "/days_type")? == 1, TYPE)?;
    }
    checks.require(flag(calls, "/valid"), "wrong live function or arguments")?;
    if streamed {
        let fragments = array(calls, "/fragments")?;
        checks.require((0..count).all(|slot| {
            fragments.iter().any(|fragment| {
                number(fragment, "/1") == Ok(slot) && number(fragment, "/2").is_ok_and(|n| n > 0)
            })
        }), "missing indexed arguments")?;
    }
    if count > 0 {
        checks.require(finish == 1, FINISH)
    } else {
        checks.require(matches!(finish, 0 | 2), "unexpected call finish without invocation")
    }
}

fn compare_row(
    row: &Value, variant: &str, streamed: bool, checks: &mut Checks,
) -> Result<()> {
    checks.require(row.get("streamed").and_then(Value::as_bool) == Some(streamed),
        "wrong tool response mode")?;
    let status = number(row, "/status")?;
    let dispatches = number(row, "/dispatches")?;
    if variant == "unknown" {
        return checks.require(status == 400 && dispatches == 0, "unknown name not refused");
    }
    checks.require(status == 200 && dispatches == 1, "wrong tool status or dispatch count")?;
    checks.require(flag(row, "/render/bytes") && flag(row, "/render/tokens")
        && flag(row, "/render/sent") && flag(row, "/render/before"),
        "tool render or prompt token mismatch")?;
    checks.require(flag(row, "/render/greedy"), "wrong tool sampling")?;
    if variant == "strictWeather" {
        checks.require(flag(row, "/render/constrained") && number(row, "/render/masks")? > 0,
            "missing strict tool constraints")?;
    }
    let calls = row.get("calls").ok_or(INVALID)?;
    if variant == "cutoff" {
        checks.require(number(calls, "/complete")? == 0 && number(calls, "/finish")? != 1,
            "truncated invocation accepted")?;
        checks.witness(flag(row, "/cutoff/partial") && number(row, "/render/native_reason")? == 1
            && number(row, "/render/budget")? == 16 && number(row, "/cutoff/tokens")? == 16,
            "missing live argument cutoff")?;
        return checks.require(flag(row, "/cutoff/pending") && flag(row, "/cutoff/cut")
            && number(calls, "/finish")? == 2, "wrong interrupted tool projection");
    }
    check_choices(calls, variant, streamed, checks)?;
    if variant == "follow_up" {
        let expected = array(row, "/ledger/expected")?;
        let aliases = array(row, "/ledger/result_ids")?;
        checks.require(expected.len() == 2 && aliases == expected && aliases.first() != aliases.last(),
            RESULT)?;
    }
    Ok(())
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let sets = array(data, "/sets")?;
    for (mode, rows) in sets.iter().enumerate() {
        let rows = rows.as_array().ok_or(INVALID)?;
        for (row, name) in rows.iter().zip(VARIANTS.into_iter().chain(["follow_up"])) {
            compare_row(row, name, mode == 1, checks)?;
        }
        checks.require(!flag(data, "/failed") || rows.len() == VARIANTS.len() + 1,
            "tool exchange failed before comparison")?;
        checks.witness(rows.len() == VARIANTS.len() + 1, "incomplete live tool set")?;
        checks.require(rows.first().and_then(|row| row.pointer("/calls/places"))
            == rows.last().and_then(|row| row.pointer("/ledger/places")),
            "replayed a different call pair")?;
    }
    checks.require(!flag(data, "/failed"), "live tool collection failed")?;
    checks.witness(!flag(data, "/blocked") && sets.len() == 2 && number(data, "/denominator")? == 2,
        "missing live tool mode")?;
    checks.require(number(data, "/dispatches")? == 20 && flag(data, "/released"),
        "unexpected tool dispatch or release")?;
    let compatibility = data.get("compatibility").ok_or(REFERENCE)?;
    checks.witness(compatibility.is_object(), "missing Attach comparison")?;
    checks.require(!flag(compatibility, "/rejected"), "Attach rejected alternating calls")?;
    checks.require(number(compatibility, "/count")? == 2 && flag(compatibility, "/bindings")
        && flag(compatibility, "/done") && flag(compatibility, "/finish"),
        "wrong Attach reconstruction")?;
    checks.require(compatibility.get("indexes") == compatibility.get("expected")
        && compatibility.get("expected") == Some(&json!([0, 1, 0, 1])), CROSSED)
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let (path, from, to) = match reason {
        RESULT => ("/sets/0/10/ledger/result_ids", json!([1, 0]), json!([0, 1])),
        CROSSED => ("/compatibility/indexes", json!([0, 1, 0, 1]), json!([0, 1, 1, 0])),
        TYPE => ("/sets/0/7/calls/days_type", json!(1), json!(2)),
        CORRUPT => ("/sets/1/0/calls/split/replacement", json!(false), json!(true)),
        FINISH => ("/sets/0/0/calls/finish", json!(1), json!(0)),
        _ => return Err(TARGET),
    };
    let field = data.pointer_mut(path).ok_or(TARGET)?;
    if *field != from {
        return Err(TARGET);
    }
    *field = to;
    Ok(())
}
