//! Five serial live answers outside the fifty. Start with defaults, then keep
//! one service and its exact settings through each overrun and recovery.
mod grade;
mod preflight;
mod trace;
mod watch;

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_chat::{ChatMessage, ContentPart, Conversation, ModelFiles, PreparedPrompt, ResponseFormat};
use splash_core::{GenerationEnd, Observation as Event, WorkerStage};
use splash_features::fixtures::model_dir;
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use super::super::{live, observe};
use super::{Checks, Context, Fault, Result, TokenTable};
use watch::Watch;

pub(super) use grade::{compare, mutate};

const MISSING: Fault = Fault::Blocked("incomplete pattern evidence");
const RELEASE: Fault = Fault::Fail("pattern worker or capacity release");
const DISPATCH: Fault = Fault::Fail("wrong pattern dispatch");

#[derive(Default, Deserialize, Serialize)]
struct Timing {
    configuration: Vec<Value>,
    clients: Vec<Value>,
    rows: Vec<Row>,
    floor: u64,
    failed: bool,
    blocked: bool,
}

#[derive(Deserialize, Serialize)]
struct Row {
    engine: u32,
    effective: [u8; 32],
    gateway: [u64; 2],
    frame: u64,
    validation: usize,
    worker_ns: u64,
    release_ns: u64,
    peak: u64,
    status: u16,
    validation_error: bool,
    accepted: bool,
    exact: bool,
    delivered: bool,
    context: u32,
    prompt: usize,
    allowance: u32,
    trace: trace::Trace,
}

fn target(name: &str) -> Vec<String> {
    match name {
        "C" => ('a'..='f').map(|c| c.to_string().repeat(4096)).collect(),
        "B" => vec!["a".repeat(65_536)],
        _ => vec!["a".repeat(4096)],
    }
}

struct Dispatch {
    body: Value,
    prompt: PreparedPrompt,
    context: u32,
    expected: Value,
}

async fn prepare(
    service: &live::Live<'_>, base: &Value, profiles: &Value, name: &str,
) -> Result<Dispatch> {
    let status = service.status().await?;
    if status.get("engine_pid").and_then(Value::as_u64) != Some(u64::from(service.engine)) {
        return Err(Fault::Fail("pattern service restarted"));
    }
    let context = status.get("max_context_tokens").and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok()).ok_or(MISSING)?;
    let fixture = profiles.get(name).ok_or(MISSING)?;
    let mut body = base.clone();
    let text = fixture.get("prompt").and_then(Value::as_str).ok_or(MISSING)?.to_owned();
    *body.pointer_mut("/messages/0/content").ok_or(MISSING)? = json!(text);
    *body.pointer_mut("/response_format/json_schema/schema").ok_or(MISSING)? =
        fixture.get("schema").ok_or(MISSING)?.clone();
    let mut values = target(name);
    let expected = if name == "C" { json!(values) } else { json!(values.pop().ok_or(MISSING)?) };
    // Bound the compact target even at one token per byte, with the reviewed
    // reserve. An actual rendering, not the static 4096-token estimate, must fit.
    let bytes = serde_json::to_vec(&expected).map_err(|_| MISSING)?.len();
    let allowance = u32::try_from(bytes + 2048).map_err(|_| MISSING)?;
    body.as_object_mut().ok_or(MISSING)?
        .insert("max_completion_tokens".into(), json!(allowance));
    spawn_blocking(move || {
        let mut conversation = Conversation {
            messages: vec![ChatMessage::User(vec![ContentPart::Text(text)])],
            response_format: ResponseFormat::try_from(body.get("response_format").ok_or(MISSING)?)
                .map_err(|_| MISSING)?,
            max_completion_tokens: Some(i64::from(allowance)),
            ..Conversation::default()
        };
        conversation.thinking.enable_thinking = Some(false);
        conversation.sampling.temperature = Some(0.0);
        let prompt = ModelFiles::load(model_dir()).and_then(|model|
            model.prepare_conversation(&conversation)).map_err(|_| MISSING)?.prompt;
        if prompt.tokens.is_empty() || prompt.output_budget(context).ok() != Some(allowance) {
            return Err(Fault::Blocked("pattern completion cannot fit live context"));
        }
        Ok(Dispatch { body, prompt, context, expected })
    }).await.map_err(|_| MISSING)?
}

fn nanos(duration: Duration) -> Result<u64> {
    u64::try_from(duration.as_nanos()).map_err(|_| MISSING)
}

async fn released(
    service: &live::Live<'_>, id: &str,
) -> Result<(observe::Request, u64, u64)> {
    let start = Instant::now();
    loop {
        let snapshot = service.observer.snapshot()?;
        let request = snapshot.request(id)?;
        let [trace] = request.validations.as_slice() else { return Err(MISSING) };
        let closed = trace.closed_at();
        let worker = request.core.iter().find_map(|(at, e)|
            matches!(e, Event::WorkerReleased(WorkerStage::Finalize)).then_some(*at));
        let capacity = request.core.iter().find_map(|(at, e)|
            matches!(e, Event::CapacityReleased).then_some(*at));
        let finished = request.admission.iter().find_map(|e|
            matches!(e.state, AdmissionState::Finished { slots: 0 }).then_some(e.at));
        let charge = request.admission.iter().find_map(|e|
            matches!(e.state, AdmissionState::Released { total: 0, .. }).then_some(e.at));
        if let (Some(closed), Some(worker), Some(capacity), Some(finished), Some(charge)) =
            (closed, worker, capacity, finished, charge)
        {
            if !request.core.iter().any(|(at, e)|
                matches!(e, Event::WorkerStarted(WorkerStage::Finalize)) && *at <= trace.opened_at)
                || closed > worker || capacity < worker
            {
                return Err(RELEASE);
            }
            let last = capacity.max(finished).max(charge);
            service.observer.ensure_released()?;
            return Ok((request.clone(), nanos(closed.duration_since(trace.opened_at))?,
                nanos(last.duration_since(closed))?));
        }
        if start.elapsed() >= Duration::from_secs(2) {
            return Err(RELEASE);
        }
        sleep(Duration::from_millis(1)).await;
    }
}

async fn record(
    service: &live::Live<'_>, table: &TokenTable, guard: &Watch,
    index: usize, dispatch: Dispatch, wire: live::Wire,
) -> Result<Row> {
    let id = wire.request_id(&service.observer.snapshot()?)?;
    let gateway = u128::from_str_radix(&id, 16).map_err(|_| MISSING)?;
    let (request, worker_ns, release_ns) = released(service, &id).await?;
    let peak = guard.release(index, &id)?;
    let [trace] = request.validations.as_slice() else { return Err(MISSING) };
    let [(_, input)] = request.validation_inputs.as_slice() else { return Err(MISSING) };
    let [render] = request.renders.as_slice() else { return Err(MISSING) };
    let actual = request.sent()?;
    let done = request.done()?;
    if trace.request_id.as_ref() != id || trace.validation_id != index + 1
        || render.prompt.tokens != dispatch.prompt.tokens
        || actual.prompt_tokens != dispatch.prompt.tokens
        || Some(actual.max_output_tokens) != dispatch.prompt.max_output_tokens
        || !request.core.iter().any(|(_, e)| matches!(e,
            Event::Projected { end: GenerationEnd::Natural, matched_stop: false, cut_in_call: false, .. }))
        || done.reason != 0 || table.visible(&request.committed()?)? != input.as_bytes()
    {
        return Err(DISPATCH);
    }
    let reply = wire.json()?;
    let delivered = reply.pointer("/choices/0/message/content").and_then(Value::as_str)
        == Some(input.as_ref()) && reply.pointer("/choices/0/finish_reason").and_then(Value::as_str)
        == Some("stop");
    Ok(Row {
        engine: service.engine, effective: service.effective_sha256,
        gateway: [(gateway >> 64) as u64, gateway as u64],
        frame: actual.request_id, validation: trace.validation_id, worker_ns, release_ns, peak,
        status: wire.status,
        validation_error: reply.pointer("/error/code").and_then(Value::as_str)
            == Some("output_validation_failed"),
        accepted: wire.status == 200 || reply.get("choices").is_some(),
        exact: serde_json::from_str::<Value>(input).ok().as_ref() == Some(&dispatch.expected),
        delivered, context: dispatch.context, prompt: actual.prompt_tokens.len(),
        allowance: actual.max_output_tokens, trace: trace::read(trace)?,
    })
}

async fn profile(
    ctx: &Context, table: &TokenTable, profiles: &Value, base: &Value,
    name: &str, timing: &mut Timing,
) -> Result<()> {
    let mut names = vec![name];
    if name != "A" {
        names.push("A");
    }
    let fixture = profiles.get(name).ok_or(MISSING)?;
    let setting = |key| fixture.get(key).and_then(Value::as_u64).and_then(std::num::NonZeroU64::new);
    let profile = live::Profile {
        pattern_match_timeout_us: setting("pattern_match_timeout_us"),
        pattern_cpu_budget_us: setting("pattern_cpu_budget_us"),
        ..live::Profile::default()
    };
    let inputs = names.iter().map(|id| target(id)).collect();
    let (guard, mut child) = Watch::launch(ctx.pattern_base_rss_bytes, inputs).await?;
    let observer = observe::Observer::configured(observe::Options {
        patterns: Some(guard.clone()), ..observe::Options::default()
    });
    let result = live::with_profile(ctx, observer, profile, async |service| {
        if name == "A" {
            timing.clients = preflight::overrides(service, base).await?;
            preflight::compare(&timing.configuration, &timing.clients, &mut Checks::default())?;
        }
        for (index, fixture) in names.into_iter().enumerate() {
            let dispatch = prepare(service, base, profiles, fixture).await?;
            let wire = match guard.chat(service, &dispatch.body, index, &mut child).await {
                Ok(wire) => wire,
                Err(fault) => {
                    // A disconnect requests cancellation but does not prove release.
                    // Keep the independent timer armed through shutdown if stuck.
                    if let Some(id) = guard.started(index) {
                        let id = format!("{id:032x}");
                        let (_, _, release_ns) = released(service, &id).await?;
                        if release_ns > 2_000_000_000 {
                            return Err(RELEASE);
                        }
                        let _ = guard.release(index, &id);
                    }
                    return Err(fault);
                }
            };
            let row = record(service, table, &guard, index, dispatch, wire).await?;
            timing.rows.push(row);
        }
        Ok(())
    }).await;
    let cleanup = guard.finish(child).await;
    match cleanup {
        Err(fault @ Fault::Fail(_)) => Err(fault),
        _ => result.and(cleanup),
    }
}

pub(super) async fn collect(ctx: &Context, table: &TokenTable) -> Result<Value> {
    let profiles = ctx.fixtures.json("pattern-profiles.json")?;
    let schema = ctx.fixtures.json("schema.json")?;
    let base = schema.get("request").ok_or(MISSING)?;
    let mut timing = Timing {
        configuration: preflight::collect(ctx, &profiles).await?,
        floor: ctx.pattern_base_rss_bytes,
        ..Timing::default()
    };
    for name in ["A", "B", "C"] {
        if let Err(fault) = profile(ctx, table, &profiles, base, name, &mut timing).await {
            timing.failed = matches!(fault, Fault::Fail(_));
            timing.blocked = !timing.failed;
            break;
        }
    }
    serde_json::to_value(timing).map_err(|_| MISSING)
}
