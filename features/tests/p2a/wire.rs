//! WIRE-1, chat transport. A terminal marker alone cannot prove success.
//! Exercise the two fixed sets once each, with independent cold homes.
mod accounting;
mod client;
mod recovery;

use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::FrameType;
use splash_features::fixtures::model_dir;

use super::live::{self, Live};
use super::observe::Observer;
use super::schema::cohort_tokens::TokenTable;
use super::{Checks, Context, Fault, Observation, Result};

const MODEL: &str = "missing served model";
const FAILURE: &str = "unclassified stream failure";
const TIMING: &str = "missing finish timings";
const CACHE: &str = "missed prefix hit";
const REASONING: &str = "lost reasoning count";
const MISSING: &str = "missing draft metric";
const SPURIOUS: &str = "spurious draft metric";
const INPUT: Fault = Fault::Blocked("missing wire fixture");
const RECORD: Fault = Fault::Blocked("incomplete wire observation");
const TARGET: Fault = Fault::Blocked("missing wire control target");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Cold, Warm, Thinking, Active, Inactive, Greeting,
    NullOptions, Unknown, Disabled, NullUsage, Loss, Recovery,
}

fn schedule(stream: bool) -> &'static [Turn] {
    use Turn::*;
    if stream {
        &[Cold, Warm, Thinking, Active, Inactive, Greeting, Disabled, NullUsage, Loss, Recovery]
    } else {
        &[Cold, Warm, Thinking, Active, Inactive, Greeting, NullOptions, Unknown]
    }
}

fn number(value: &Value, key: &str) -> Option<u64> {
    value.get(key).and_then(Value::as_u64)
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool) == Some(true)
}

struct Reference {
    wire: Value,
    enabled: Value,
    prompt: Vec<u32>,
}

impl Reference {
    fn load(ctx: &Context) -> Result<Self> {
        let wire = ctx.fixtures.json("wire.json")?;
        let index = ctx.fixtures.json("tokenizer/index.json")?;
        let enabled = index.get("THINK-1").and_then(Value::as_array).ok_or(INPUT)?
            .iter().find(|row| row.get("id").and_then(Value::as_str) == Some("enabledKeep"))
            .and_then(|row| row.get("request")).cloned().ok_or(INPUT)?;
        let ids = index.pointer("/renders/enabledKeep/ids").cloned().ok_or(INPUT)?;
        let prompt = serde_json::from_value(ids).map_err(|_| INPUT)?;
        Ok(Self { wire, enabled, prompt })
    }

    fn body(&self, turn: Turn, stream: bool, model: &str) -> Result<Value> {
        let mut body = match turn {
            Turn::Thinking => self.enabled.clone(),
            _ => self.wire.get("request").cloned().ok_or(INPUT)?,
        };
        let fields = body.as_object_mut().ok_or(INPUT)?;
        let variant = match turn {
            Turn::Disabled => 2,
            Turn::NullUsage => 3,
            Turn::NullOptions => 4,
            Turn::Unknown => 5,
            _ => usize::from(stream),
        };
        let options = self.wire.get("variants").and_then(|rows| rows.get(variant)).ok_or(INPUT)?;
        for key in ["stream", "stream_options"] {
            if let Some(value) = options.get(key) {
                fields.insert(key.into(), value.clone());
            }
        }
        let selected = if turn == Turn::Unknown {
            options.get("model").cloned().ok_or(INPUT)?
        } else {
            json!(model)
        };
        fields.insert("model".into(), selected);
        let content = match turn {
            Turn::Cold | Turn::Warm => {
                let prefix = self.wire.pointer("/activity/prefix").and_then(Value::as_str)
                    .ok_or(INPUT)?;
                let suffix = self.wire.pointer("/activity/suffixes")
                    .and_then(|items| items.get(usize::from(turn == Turn::Warm)))
                    .and_then(Value::as_str).ok_or(INPUT)?;
                format!("{prefix}{suffix}")
            }
            Turn::Active => {
                fields.insert("max_completion_tokens".into(), json!(96));
                "Write a numbered orchard inventory of 50 items.".into()
            }
            Turn::Inactive => {
                fields.insert("max_completion_tokens".into(), json!(1));
                "Name one orchard fruit.".into()
            }
            Turn::Loss => {
                fields.insert("max_completion_tokens".into(), json!(2048));
                "Write a numbered list of 500 orchard tasks, one per line.".into()
            }
            _ => return Ok(body),
        };
        *body.pointer_mut("/messages/0/content").ok_or(INPUT)? = json!(content);
        Ok(body)
    }
}

// live::with_daemon issues one credential-free GET without redirects,
// proxies or retry. Keep the actual model in memory only.
fn discovery(live: &Live<'_>) -> Result<Value> {
    let response = live.discovery.json()?;
    let models = response.get("data").and_then(Value::as_array).ok_or(Fault::Fail(MODEL))?;
    let path = model_dir();
    let name = path.file_name().and_then(|s| s.to_str()).ok_or(INPUT)?;
    let owner = path.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str()).ok_or(INPUT)?;
    let expected = format!("{owner}/{name}");
    let ids: Vec<bool> = models.iter().map(|row| {
        row.get("id").and_then(Value::as_str) == Some(expected.as_str()) && live.model == expected
    }).collect();
    Ok(json!({
        "status": live.discovery.status, "anonymous": true,
        "list": response.get("object").and_then(Value::as_str) == Some("list"),
        "models": ids
    }))
}

fn catalog(value: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(number(value, "status") == Some(200) && flag(value, "anonymous")
        && flag(value, "list") && value.get("models") == Some(&json!([true])), MODEL)
}

async fn exchange(
    live: &Live<'_>, reference: &Reference, table: &TokenTable, turn: Turn, stream: bool,
) -> Result<Value> {
    let body = reference.body(turn, stream, &live.model)?;
    let linked = body.get("model").and_then(Value::as_str) == Some(live.model.as_str());
    let (wire, loss) = if turn == Turn::Loss {
        let (response, proof) = recovery::interrupt(live, &body).await?;
        (response, Some(proof))
    } else {
        (live.chat(&body).await?, None)
    };
    let snapshot = live.observer.snapshot()?;
    let id = wire.request_id(&snapshot)?;
    let request = snapshot.request(&id)?;
    let dispatches = request.count(FrameType::Request);
    let elapsed = wire.finished.ok_or(RECORD)?.duration_since(wire.started);
    let mut row = json!({
        "stream": stream, "status": wire.status, "linked": linked, "dispatches": dispatches,
        "elapsed_us": elapsed.as_micros() as u64
    });
    let fields = row.as_object_mut().ok_or(RECORD)?;
    if matches!(turn, Turn::NullOptions | Turn::Unknown) {
        let response = wire.json()?;
        let exact = if turn == Turn::Unknown {
            response.get("error") == Some(reference.wire.pointer("/variants/5/error").ok_or(INPUT)?)
        } else {
            response.pointer("/error/type").and_then(Value::as_str) == Some("invalid_request_error")
                && ["/error/message", "/error/code"].iter().all(|key| {
                    response.pointer(key).and_then(Value::as_str).is_some_and(|s| !s.is_empty())
                })
        };
        fields.insert("error".into(), json!(exact && response.get("choices").is_none()));
    } else {
        let response = client::read(&wire, stream, &live.model)?;
        fields.insert("response".into(), response);
        if let Some(proof) = loss {
            fields.insert("loss".into(), proof);
            fields.insert("engine_id".into(), json!(request.start()?.request_id));
        } else {
            let engine = accounting::observe(request, table, reference, turn)?;
            fields.insert("engine".into(), engine);
        }
    }
    Ok(row)
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let reference = Reference::load(ctx)?;
    let table = TokenTable::load().await?;
    let mut sets = Vec::new();
    let mut observed = 0;
    for stream in [false, true] {
        let observer = Observer::new();
        let mut rows = Vec::new();
        let mut attempted = 0_u64;
        let mut set = json!({"stream": stream, "denominator": schedule(stream).len()});
        let result = live::with_daemon(ctx, observer.clone(), async |live| {
            let fields = set.as_object_mut().ok_or(RECORD)?;
            fields.insert("effective_sha256".into(), json!(live.effective_sha256));
            let catalog_row = discovery(live)?;
            let grade = catalog(&catalog_row, &mut Checks::default());
            fields.insert("discovery".into(), catalog_row);
            grade?;
            for &turn in schedule(stream) {
                attempted += 1;
                let mut row = exchange(live, &reference, &table, turn, stream).await?;
                if turn == Turn::Recovery {
                    let status = live.status().await?;
                    let pid = number(&status, "engine_pid");
                    let replacement = rows.last().and_then(|loss: &Value| loss.get("loss"))
                        .and_then(|proof| number(proof, "replacement"));
                    row.as_object_mut().ok_or(RECORD)?.insert("same_worker".into(),
                        json!(pid.is_some() && pid == replacement));
                }
                let grade = compare_row(&row, turn, stream, &mut Checks::default());
                rows.push(row);
                grade?;
            }
            Ok(())
        }).await;
        let snapshot = observer.snapshot()?;
        let (mut slots, mut bytes) = (0, 0);
        for event in snapshot.requests.values().flat_map(|req| &req.admission) {
            match event.state {
                AdmissionState::Acquired { slots: count } => slots = slots.max(count),
                AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                    bytes = bytes.max(total);
                }
                _ => {}
            }
        }
        let dispatches = snapshot.dispatches();
        let complete = rows.len() == schedule(stream).len();
        observed += u64::from(complete);
        let fields = set.as_object_mut().ok_or(RECORD)?;
        fields.insert("rows".into(), json!(rows));
        fields.insert("attempted".into(), json!(attempted));
        fields.insert("peak_slots".into(), json!(slots));
        fields.insert("peak_input_bytes".into(), json!(bytes));
        fields.insert("dispatches".into(), json!(dispatches));
        fields.insert("failed".into(), json!(matches!(result, Err(Fault::Fail(_)))));
        fields.insert("blocked".into(), json!(matches!(result, Err(Fault::Blocked(_)))));
        sets.push(set);
        if result.is_err() || dispatches != if stream { 10 } else { 6 } {
            break;
        }
    }
    Ok(Observation {
        attempted: sets.len() as u64, observed,
        data: json!({"denominator": 2, "sets": sets}),
    })
}

fn compare_row(row: &Value, turn: Turn, stream: bool, checks: &mut Checks) -> Result<()> {
    checks.require(flag(row, "stream") == stream && flag(row, "linked") == (turn != Turn::Unknown),
        "unlinked discovered model")?;
    let status = number(row, "status");
    let dispatches = number(row, "dispatches");
    if matches!(turn, Turn::NullOptions | Turn::Unknown) {
        let expected = if turn == Turn::Unknown { 404 } else { 400 };
        return checks.require(status == Some(expected) && dispatches == Some(0)
            && flag(row, "error"), "wrong wire refusal");
    }
    checks.require(status == Some(200) && dispatches == Some(1), "wrong wire dispatch")?;
    let response = row.get("response").ok_or(RECORD)?;
    if turn == Turn::Loss {
        return recovery::compare(row, response, checks);
    }
    if turn == Turn::Recovery {
        checks.require(flag(row, "same_worker") && flag(response, "content"),
            "replacement failed follow-up chat")?;
    }
    let usage = !matches!(turn, Turn::Disabled | Turn::NullUsage);
    client::compare(response, stream, usage, checks)?;
    accounting::compare(row.get("engine").ok_or(RECORD)?, response, turn, usage, checks)
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let sets = data.get("sets").and_then(Value::as_array).ok_or(RECORD)?;
    for (index, set) in sets.iter().enumerate() {
        let stream = index == 1;
        if let Some(list) = set.get("discovery") {
            catalog(list, checks)?;
        }
        let rows = set.get("rows").and_then(Value::as_array).ok_or(RECORD)?;
        for (row, &turn) in rows.iter().zip(schedule(stream)) {
            compare_row(row, turn, stream, checks)?;
        }
        checks.require(!flag(set, "failed"), "wire collection or shutdown failure")?;
        checks.witness(!flag(set, "blocked") && set.get("discovery").is_some()
            && rows.len() == schedule(stream).len()
            && number(set, "attempted") == Some(rows.len() as u64)
            && number(set, "denominator") == Some(rows.len() as u64),
            "missing wire variant or isolation proof")?;
        checks.require(flag(set, "stream") == stream
            && number(set, "dispatches") == Some(if stream { 10 } else { 6 }),
            "unexpected wire dispatch count")?;
    }
    checks.witness(sets.len() == 2 && number(data, "denominator") == Some(2),
        "missing wire mode")
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let path = match reason {
        MODEL => "/sets/0/discovery/models",
        FAILURE => "/sets/1/rows/8/response/events",
        TIMING => "/sets/1/rows/6/response",
        CACHE => "/sets/0/rows/1/response/usage/cached",
        REASONING => "/sets/0/rows/2/response/usage/reasoning",
        MISSING => "/sets/0/rows/3/response/timings",
        SPURIOUS => "/sets/0/rows/4/response/timings",
        _ => return Err(TARGET),
    };
    let target = data.pointer_mut(path).ok_or(TARGET)?;
    match reason {
        MODEL if *target == json!([true]) => *target = json!([]),
        FAILURE => {
            let events = target.as_array_mut().ok_or(TARGET)?;
            let index = events.iter().position(|e| number(e, "kind") == Some(client::ERROR))
                .ok_or(TARGET)?;
            events.remove(index);
        }
        TIMING => {
            target.as_object_mut().ok_or(TARGET)?.remove("timings").ok_or(TARGET)?;
        }
        CACHE | REASONING if target.as_u64().is_some_and(|n| n > 0) => *target = json!(0),
        MISSING => {
            target.as_object_mut().ok_or(TARGET)?.remove("draft_n").ok_or(TARGET)?;
        }
        SPURIOUS if target.get("draft_n").is_none() => {
            target.as_object_mut().ok_or(TARGET)?.insert("draft_n".into(), json!(1));
        }
        _ => return Err(TARGET),
    }
    Ok(())
}
