//! AGENT-1 compares the real UAR, MCP and daemon observations for two
//! isolated jobs. Negative commands operate on numeric evidence only.
mod client;
mod provider;
mod service;
mod trace;
mod weather;

use std::fs::DirBuilder;
use std::os::unix::fs::DirBuilderExt;

use serde_json::{Value, json};
use splash_api::AdmissionState;

use super::observe::Observer;
use super::{Checks, Context, Fault, Observation, Result, live};

const INVALID: Fault = Fault::Fail("missing or malformed agent field");
const MUTATION: Fault = Fault::Blocked("agent control target unavailable");
const MISSING: &str = "missing weather execution";
const COUNTS: &str = "wrong per-turn usage";
const FOREIGN: &str = "cross-job ID accepted";
const UNKNOWN: &str = "invalid weather ID accepted";

fn field<'a>(value: &'a Value, path: &str) -> Result<&'a Value> {
    value.pointer(path).ok_or(INVALID)
}

fn array<'a>(value: &'a Value, path: &str) -> Result<&'a [Value]> {
    field(value, path)?.as_array().map(Vec::as_slice).ok_or(INVALID)
}

fn string<'a>(value: &'a Value, path: &str) -> Result<&'a str> {
    field(value, path)?.as_str().ok_or(INVALID)
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let fixture = ctx.fixtures.json("agent.json")?;
    let jobs = array(&fixture, "/jobs")?;
    if jobs.len() != 2 {
        return Err(Fault::Blocked("agent job references unavailable"));
    }
    service::prerequisites().await?;
    let refusals = weather::refusals(&ctx.scratch, &fixture).await?;
    check_refusals(&refusals, &mut Checks::default())?;
    let observer = Observer::new();
    let (effective, records) = live::with_daemon(ctx, observer.clone(), async |live| {
        // The shared listener observes GET /v1/models and GET /status too.
        // Freeze those two IDs before UAR starts. Every later request must
        // resolve to exactly one observed provider turn.
        let mut ids = trace::Identities::after_discovery(&live.observer.snapshot()?)?;
        let mut records = Vec::new();
        for (index, job) in jobs.iter().enumerate() {
            let dir = ctx.scratch.join(format!("job-{index}"));
            let create = dir.clone();
            tokio::task::spawn_blocking(move || DirBuilder::new().mode(0o700).create(create))
                .await.map_err(|_| Fault::Blocked("job directory creation interrupted"))?
                .map_err(|_| Fault::Blocked("isolated UAR directory unavailable"))?;
            let (run, exchanges) = provider::observe(live, &dir, index, &fixture, job).await?;
            let record = json!({
                "trace":trace::summarize(live, &exchanges, &run, &fixture, job, &mut ids)?,
                "ledger":weather::receipts(&dir).await?,
                "uar_provider_verified":true, "uar_cleanup":true
            });
            // Preserve the offending record and denominator without sampling
            // the next job after an unexpected observation.
            let failed = check_job(&record, &mut Checks::default()).is_err();
            records.push(record);
            if failed {
                break;
            }
        }
        Ok((live.effective_sha256, records))
    }).await?;
    let final_state = observer.snapshot()?;
    let mut peak_slots = 0;
    let mut peak_input = 0;
    for event in final_state.requests.values().flat_map(|request| &request.admission) {
        match event.state {
            AdmissionState::Acquired { slots } => peak_slots = peak_slots.max(slots),
            AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                peak_input = peak_input.max(total);
            }
            _ => {}
        }
    }
    Ok(Observation {
        attempted: records.len() as u64,
        observed: records.len() as u64,
        data: json!({
            "effective_sha256":effective, "denominator":jobs.len(),
            "requests":final_state.requests.len(), "dispatches":final_state.dispatches(),
            "peak_slots":peak_slots, "peak_input_bytes":peak_input,
            "anonymous_discovery":true, "released":true, "refusals":refusals, "jobs":records
        }),
    })
}

fn check_refusals(data: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(data.get("invalid_accepted") == Some(&json!(false)), UNKNOWN)?;
    checks.require(data.get("cross_job_accepted") == Some(&json!(false)), FOREIGN)?;
    checks.require(data.get("unchanged") == Some(&json!(true)), "refusal changed job state")?;
    checks.require(data.get("no_weather") == Some(&json!(true)), "refusal disclosed weather")
}

fn counts(data: &Value, path: &str) -> Result<[u64; 3]> {
    let [input, output, total] = array(data, path)? else { return Err(INVALID) };
    Ok([
        input.as_u64().ok_or(INVALID)?, output.as_u64().ok_or(INVALID)?,
        total.as_u64().ok_or(INVALID)?,
    ])
}

fn check_job(job: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(job.get("uar_provider_verified") == Some(&json!(true)), "wrong UAR provider")?;
    checks.witness(job.get("uar_cleanup") == Some(&json!(true)), "UAR cleanup unresolved")?;
    checks.require(job.pointer("/ledger/weather") == Some(&json!(1)), MISSING)?;
    checks.require(job.pointer("/ledger/place") == Some(&json!(1)), "missing place execution")?;
    checks.require(job.pointer("/ledger/bound") == Some(&json!(true)), "weather execution order")?;
    let trace = field(job, "/trace")?;
    checks.require(trace.get("model") == Some(&json!(true)), "wrong terminal model")?;
    checks.require(trace.get("unique_run") == Some(&json!(true)), "duplicate run id")?;
    checks.require(trace.get("linked") == Some(&json!(true)), "unlinked gateway request")?;
    checks.require(trace.get("calls") == Some(&json!(2)) && trace.get("results") == Some(&json!(2)),
        "missing or duplicate agent call or result")?;
    checks.require(trace.get("facts") == Some(&json!(true)), "incorrect grounded answer")?;
    let turns = array(trace, "/turns")?;
    checks.require(turns.len() == 3, "agent provider turn count")?;
    let mut aggregate = [0u64; 3];
    for (index, turn) in turns.iter().enumerate() {
        checks.require(turn.get("advertised") == Some(&json!(true)), "wrong advertised tools")?;
        checks.require(turn.get("replayed") == Some(&json!(true)), "wrong tool replay")?;
        checks.require(turn.get("call").and_then(Value::as_bool) == Some(index < 2),
            "wrong tool turn")?;
        let gateway = counts(turn, "/gateway")?;
        let [input, output, total] = gateway;
        checks.require(input > 0 && output > 0 && input.checked_add(output) == Some(total)
            && turn.get("engine") == Some(&json!([input, output])), COUNTS)?;
        for (sum, count) in aggregate.iter_mut().zip(gateway) {
            *sum = sum.checked_add(count).ok_or(INVALID)?;
        }
    }
    checks.require(counts(trace, "/client")? == aggregate, "wrong terminal usage")
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    check_refusals(field(data, "/refusals")?, checks)?;
    checks.require(data.get("anonymous_discovery") == Some(&json!(true)), "missing anonymous model")?;
    checks.witness(data.get("released") == Some(&json!(true)), "unconfirmed daemon cleanup")?;
    let jobs = array(data, "/jobs")?;
    for job in jobs {
        check_job(job, checks)?;
    }
    checks.require(data.get("denominator") == Some(&json!(2)) && jobs.len() == 2,
        "missing agent job")?;
    checks.require(data.get("requests") == Some(&json!(8)) && data.get("dispatches") == Some(&json!(6)),
        "agent request or dispatch count")
}

fn double(value: &mut Value, path: &str) -> Result<()> {
    let items = value.pointer_mut(path).and_then(Value::as_array_mut).ok_or(MUTATION)?;
    for item in items {
        *item = json!(item.as_u64().and_then(|n| n.checked_mul(2)).ok_or(MUTATION)?);
    }
    Ok(())
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    match reason {
        MISSING => *data.pointer_mut("/jobs/0/ledger/weather").ok_or(MUTATION)? = json!(0),
        UNKNOWN => *data.pointer_mut("/refusals/invalid_accepted").ok_or(MUTATION)? = json!(true),
        FOREIGN => *data.pointer_mut("/refusals/cross_job_accepted").ok_or(MUTATION)? = json!(true),
        COUNTS => {
            let jobs = data.pointer_mut("/jobs").and_then(Value::as_array_mut).ok_or(MUTATION)?;
            for job in jobs {
                double(job, "/trace/client")?;
                let turns = job.pointer_mut("/trace/turns").and_then(Value::as_array_mut)
                    .ok_or(MUTATION)?;
                for turn in turns {
                    double(turn, "/gateway")?;
                }
            }
        }
        _ => return Err(MUTATION),
    }
    Ok(())
}
