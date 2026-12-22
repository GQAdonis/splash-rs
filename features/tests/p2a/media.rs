//! MEDIA-1, inline-vision, binding 4 (87ecfa1a). A correct description
//! cannot stand in for a cold pull, a real pixel write or a confined worker.
mod confinement;
mod exchange;
mod guards;
mod inputs;
mod monitor;
pub(super) mod pixels;
mod rejection;

use std::time::Duration;

use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{FrameType, Observation as Event};
use tokio::time::{sleep, timeout};

use super::live::{self, Live, Wire};
use super::observe::{Observer, Request};
use super::{Checks, Context, Fault, Observation, Result};

const INPUT: Fault = Fault::Blocked("missing or unsafe media reference");
const RECORD: Fault = Fault::Blocked("incomplete media observation");
const TARGET: Fault = Fault::Blocked("missing media mutation target");
const DELIVERY: &str = "missing cold pixel delivery";

fn flag(row: &Value, key: &str) -> bool {
    row.get(key).and_then(Value::as_bool) == Some(true)
}

fn number(row: &Value, key: &str) -> Result<u64> {
    row.get(key).and_then(Value::as_u64).ok_or(RECORD)
}

fn text<'a>(row: &'a Value, path: &str) -> Result<&'a str> {
    row.pointer(path).and_then(Value::as_str).ok_or(INPUT)
}

// Wait for the final consumer, not just HTTP headers. All dispatches in
// this journey are serial, so both aggregate totals must return to zero.
async fn released(live: &Live<'_>, wire: &Wire) -> Result<Request> {
    let id = wire.request_id(&live.observer.snapshot()?)?;
    released_id(live, &id).await
}

async fn released_id(live: &Live<'_>, id: &str) -> Result<Request> {
    timeout(Duration::from_secs(5), async {
        loop {
            let snapshot = live.observer.snapshot()?;
            let request = snapshot.request(id)?;
            let finished = request.admission.iter().any(|event| {
                matches!(event.state, AdmissionState::Finished { slots: 0 })
            });
            let paid = request.admission.iter().any(|event| {
                matches!(event.state, AdmissionState::Released { total: 0, .. })
            });
            let idle = request.core.is_empty() || request.core.iter().any(|(_, event)| {
                matches!(event, Event::CapacityReleased)
            });
            if finished && paid && idle {
                live.observer.ensure_released()?;
                return Ok(request.clone());
            }
            sleep(Duration::from_millis(10)).await;
        }
    }).await.map_err(|_| Fault::Fail("media capacity not released"))?
}

async fn recovery(live: &Live<'_>) -> Result<()> {
    let before = live.observer.snapshot()?.dispatches();
    let wire = live.chat(&json!({
        "model":live.model, "temperature":0, "enable_thinking":false,
        "messages":[{"role":"user","content":"Give one short greeting."}]
    })).await?;
    let answer = wire.success_json()?;
    let request = released(live, &wire).await?;
    if live.observer.snapshot()?.dispatches() != before + 1
        || request.done()?.reason != 0
        || request.count(FrameType::ImagePixels) != 0
        || answer.pointer("/choices/0/message/content").and_then(Value::as_str)
            .is_none_or(|s| s.trim().is_empty())
    {
        return Err(Fault::Fail("service unavailable after media rejection"));
    }
    Ok(())
}

async fn positive(
    ctx: &Context, live: &Live<'_>, witness: Option<splash_core::DocumentWitness>, target: &mut Value,
) -> Result<Value> {
    let document = witness.is_some();
    let name = if document { "media/document-request.json" } else { "media/images-request.json" };
    let body = ctx.fixtures.bytes(name)?;
    let reference = pixels::Reference::load(ctx, name, document)?;
    if live.observer.snapshot()?.dispatches() != 0 {
        return Err(Fault::Blocked("media cache already in use"));
    }
    let reply = exchange::post(live, body, witness, target).await?;
    if reply.status != 200 {
        return Err(Fault::Fail("cold media request refused"));
    }
    let exchange::Reply { request, body: answer, .. } = reply;
    let dispatches = live.observer.snapshot()?.dispatches();
    let table = super::schema::cohort_tokens::TokenTable::load().await?;
    let effective = live.effective_sha256;
    tokio::task::spawn_blocking(move || {
        reference.measure(&request, &answer, &table, dispatches, effective)
    }).await.map_err(|_| RECORD)?
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let mut images = Value::Null;
    let mut pdf = Value::Null;
    let mut confinement = Value::Null;
    let mut rejected = Vec::new();
    let mut attempted = 1;
    // Never replace a missing sample. Preserve the completed portion and
    // fixed denominator even when a later prerequisite or shutdown fails.
    let result: Result<()> = async {
        live::with_daemon(ctx, Observer::new(), async |live| {
            images = positive(ctx, live, None, &mut Value::Null).await?;
            pixels::compare(&images, 4, &mut Checks::default())
        }).await?;
        attempted += 1;
        confinement::observe(ctx, &mut pdf, &mut confinement).await?;
        rejection::collect(ctx, &mut rejected).await
    }.await;
    let observed = u64::from(!images.is_null()) + u64::from(!pdf.is_null());
    Ok(Observation {
        attempted,
        observed,
        data: json!({
            "images":images, "pdf":pdf, "confinement":confinement, "rejected":rejected,
            "sets":2, "attempted":attempted, "observed":observed,
            "failed":matches!(result, Err(Fault::Fail(_))),
            "blocked":matches!(result, Err(Fault::Blocked(_))),
        }),
    })
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(!flag(data, "failed"), "media exercise or cleanup failed")?;
    checks.witness(!flag(data, "blocked"), "incomplete media exercise")?;
    checks.witness(number(data, "sets")? == 2 && number(data, "attempted")? == 2
        && number(data, "observed")? == 2,
        "missing fixed media set")?;
    pixels::compare(data.get("images").ok_or(RECORD)?, 4, checks)?;
    pixels::compare(data.get("pdf").ok_or(RECORD)?, 2, checks)?;
    confinement::compare(data.get("confinement").ok_or(RECORD)?, checks)?;
    rejection::compare(data.get("rejected").ok_or(RECORD)?, checks)
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    if reason == DELIVERY {
        data.pointer_mut("/pdf/replies").and_then(Value::as_array_mut)
            .and_then(Vec::pop).ok_or(TARGET)?;
        Ok(())
    } else {
        confinement::mutate(data.get_mut("confinement").ok_or(TARGET)?, reason)
    }
}
