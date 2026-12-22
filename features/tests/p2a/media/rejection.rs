//! Grade production callbacks against independently measured inputs. The
//! privileged observer supplies process, network and filesystem effects only.
use std::panic::AssertUnwindSafe;

use futures::FutureExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{FrameType, MediaEvent, Observation as Event};
use tokio::task::spawn_blocking;

use super::guards::{self, Guard};
use super::monitor::{Arm, combine};
use super::{Checks, Context, Fault, Observer, RECORD, Request, Result, exchange, inputs, live, recovery};

const CASES: usize = 10;
const MONITOR: Fault = Fault::Blocked("missing independent media coverage");
const EXPANSION: Fault = Fault::Fail("media expansion or dispatch after refusal");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Proof {
    worker_sha256: Value,
    effects: Coverage,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Coverage {
    index: usize,
    lost: u64,
    network: u64,
    reads: u64,
    launches: u64,
    worker_pid: u32,
    worker_born_ns: u64,
    confined: bool,
    reaped: u64,
    fallback: u64,
    temporary: u64,
    leaked: u64,
    peak_bytes: u64,
}

impl Coverage {
    fn safety(&self, index: usize) -> Result<()> {
        if self.network != 0 || self.reads != 0 || self.fallback != 0 || self.temporary != 0
            || self.leaked != 0 || self.launches > u64::from(index == 0)
            || (self.launches != 0 && !self.confined)
        {
            return Err(Fault::Fail("unsafe media refusal"));
        }
        Ok(())
    }
}

fn coverage(arm: Arm, target: Value, index: usize) -> Result<(Coverage, [u8; 32])> {
    let record = arm.finish(target)?;
    let proof: Proof = serde_json::from_value(record.trace).map_err(|_| MONITOR)?;
    let effects = proof.effects;
    effects.safety(index)?;
    if !record.complete || effects.index != index || effects.lost != 0 {
        return Err(MONITOR);
    }
    if effects.reaped != effects.launches {
        return Err(Fault::Fail("media refusal worker not reaped"));
    }
    if index == 0 {
        if !arm.matches("worker", proof.worker_sha256.as_str().ok_or(MONITOR)?)? {
            return Err(Fault::Fail("wrong PDF executable"));
        }
        if effects.worker_pid <= 1 || effects.worker_born_ns == 0 {
            return Err(MONITOR);
        }
    } else if !proof.worker_sha256.is_null() || effects.worker_pid != 0
        || effects.worker_born_ns != 0 || effects.confined
    {
        return Err(MONITOR);
    }
    Ok((effects, record.digest))
}

#[derive(Default, Deserialize, Serialize)]
struct Stages {
    guards: Vec<Guard>,
    rejected: Vec<Guard>,
    page_pid: u32,
    rasters: usize,
    scales: usize,
    page_text: usize,
    page_rasters: usize,
}

fn stages(request: &Request) -> Result<Stages> {
    let mut seen = Stages::default();
    for admission in &request.admission {
        if let AdmissionState::FileReferenceRejected { message, part, file_id, file_url } = admission.state {
            let id = match (message, part, file_id, file_url) {
                (0, 1, false, true) => 3,
                (0, 1, true, false) => 4,
                _ => return Err(Fault::Fail("wrong file reference guard")),
            };
            seen.rejected.push(Guard(id, 1, 0));
        }
    }
    for event in guards::events(request) {
        match event {
            MediaEvent::PageCount { pid, actual, maximum, rejected: true } => {
                seen.page_pid = pid;
                seen.rejected.push(Guard(1, actual as u64, maximum as u64));
            }
            MediaEvent::InvalidPdfEncoding => seen.rejected.push(Guard(2, 0, 0)),
            MediaEvent::Guard { index: 0, limit, actual, maximum } if seen.rejected.is_empty() => {
                seen.guards.push(guards::observed(limit, actual, maximum));
            }
            MediaEvent::Rejected { index: 0, limit, actual, maximum } => {
                seen.rejected.push(guards::observed(limit, actual, maximum));
            }
            MediaEvent::Raster { .. } => seen.rasters += 1,
            MediaEvent::Resize { .. } => seen.scales += 1,
            MediaEvent::PageText { .. } => seen.page_text += 1,
            MediaEvent::PageRaster { .. } => seen.page_rasters += 1,
            _ => return Err(Fault::Fail("wrong media stage or image index")),
        }
    }
    Ok(seen)
}

#[derive(Deserialize, Serialize)]
struct Row {
    index: usize,
    effective_sha256: [u8; 32],
    status: u16,
    reason: bool,
    reserved: usize,
    released: usize,
    dispatches: usize,
    submissions: usize,
    pixel_frames: usize,
    renders: usize,
    seen: Stages,
    expected: Vec<Guard>,
    proof: Option<Coverage>,
    os_sha256: Option<[u8; 32]>,
    recovered: bool,
}

fn measure(
    service: &live::Live<'_>, index: usize, before: usize, input: inputs::Input, reply: exchange::Reply,
) -> Result<Row> {
    let request = reply.request;
    let dispatches = service.observer.snapshot()?.dispatches().checked_sub(before).ok_or(RECORD)?;
    let seen = stages(&request)?;
    let code = reply.body.pointer("/error/code").and_then(Value::as_str);
    let message = reply.body.pointer("/error/message").and_then(Value::as_str);
    let reason = code == Some("invalid_request_error") && message == Some(input.reason.as_str());
    if reply.status != 400 || !reason {
        return Err(Fault::Fail("wrong media refusal"));
    }
    if dispatches != 0 || seen.rasters + seen.scales + seen.page_text + seen.page_rasters > 0 {
        return Err(EXPANSION);
    }
    let reserved = request.admission.iter().find_map(|event| match event.state {
        AdmissionState::Reserved { bytes, total } if total == bytes && bytes == input.body.len() => Some(bytes),
        _ => None,
    }).ok_or(RECORD)?;
    let released = request.admission.iter().find_map(|event| match event.state {
        AdmissionState::Released { bytes, total: 0 } => Some(bytes),
        _ => None,
    }).ok_or(RECORD)?;
    Ok(Row {
        index, effective_sha256:service.effective_sha256,
        status:reply.status, reason, reserved, released, dispatches,
        submissions:request.core.iter().filter(|(_, event)| matches!(event, Event::Submitted { .. })).count(),
        pixel_frames:request.count(FrameType::ImagePixels) + request.count(FrameType::PixelsRequest),
        renders:request.renders.len(), seen, expected:input.expected,
        proof:None, os_sha256:None, recovered:false,
    })
}

async fn observe(ctx: &Context, service: &live::Live<'_>, index: usize) -> Result<Row> {
    let input = inputs::prepare(ctx, index).await?;
    let before = service.observer.snapshot()?.dispatches();
    let root = ctx.scratch.clone();
    let arm = spawn_blocking(move || {
        Arm::open(&root, &format!("reject-{index}"), json!({"index":index}))
    }).await.map_err(|_| MONITOR)??;
    let mut target = Value::Null;
    let local = AssertUnwindSafe(async {
        let reply = exchange::post(service, &input.body, None, &mut target).await?;
        measure(service, index, before, input, reply)
    }).catch_unwind().await.map_err(|_| Fault::Fail("interrupted media refusal")).and_then(|r| r);
    let external = spawn_blocking(move || coverage(arm, target, index)).await
        .map_err(|_| MONITOR).and_then(|result| result);
    let external = match external {
        Ok(value) => Ok(Some(value)),
        Err(Fault::Blocked(_)) => Ok(None),
        Err(failure) => Err(failure),
    };
    let (mut row, proof) = combine(local, external)?;
    if let Some((effects, digest)) = proof {
        row.proof = Some(effects);
        row.os_sha256 = Some(digest);
    }
    Ok(row)
}

fn check(row: &Row, index: usize, checks: &mut Checks) -> Result<()> {
    checks.require(row.index == index && row.status == 400 && row.reason, "wrong media refusal")?;
    let seen = &row.seen;
    checks.require(row.dispatches == 0 && row.submissions == 0 && row.pixel_frames == 0
        && row.renders == 0 && seen.rasters == 0 && seen.scales == 0
        && seen.page_text == 0 && seen.page_rasters == 0, "media expansion or dispatch after refusal")?;
    checks.require(row.reserved > 0 && row.reserved == row.released, "media reservation leak")?;
    let guard = [1, 2, 3, 4, 5, 6, 7, 7, 8, 9].get(index).copied().ok_or(RECORD)?;
    let last = *row.expected.last().ok_or(RECORD)?;
    let expected = if index >= 4 { row.expected.as_slice() } else { &[] };
    checks.require(last.0 == guard && seen.rejected.iter().all(|g| *g == last)
        && expected.starts_with(&seen.guards), "wrong media guard or operands")?;
    checks.witness(!seen.rejected.is_empty() && seen.guards.len() == expected.len(),
        "missing media guard observation")?;
    checks.require(seen.rejected == [last], "repeated rejection")?;
    if index == 9 {
        checks.require(seen.guards.ends_with(&[
            Guard(8, 51, 100), Guard(7, 67_108_864, 67_108_864),
            Guard(9, 3_422_552_064, 3_355_443_200),
        ]), "JPEG work guard bypassed")?;
    }
    checks.witness(row.proof.is_some() && row.os_sha256.is_some(), "missing media host observation")?;
    let proof = row.proof.as_ref().ok_or(MONITOR)?;
    proof.safety(index)?;
    checks.witness(proof.index == index && proof.lost == 0 && proof.peak_bytes > 0
        && proof.launches == u64::from(index == 0) && proof.reaped == proof.launches
        && proof.worker_pid == seen.page_pid && (index != 0 || seen.page_pid > 1),
        "incomplete media host coverage")
}

pub(super) async fn collect(ctx: &Context, rows: &mut Vec<Value>) -> Result<()> {
    live::with_daemon(ctx, Observer::new(), async |service| {
        for index in 0..CASES {
            let row = observe(ctx, service, index).await?;
            rows.push(json!(row));
            check(&row, index, &mut Checks::default())?;
            recovery(service).await?;
            *rows.last_mut().and_then(|item| item.get_mut("recovered")).ok_or(RECORD)? =
                Value::Bool(true);
        }
        Ok(())
    }).await
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let rows = data.as_array().ok_or(RECORD)?;
    checks.witness(rows.len() == CASES, "missing refusal case")?;
    for (i, value) in rows.iter().enumerate() {
        let row: Row = serde_json::from_value(value.clone()).map_err(|_| RECORD)?;
        check(&row, i, checks)?;
        checks.require(row.recovered, "failed media recovery")?;
    }
    Ok(())
}

