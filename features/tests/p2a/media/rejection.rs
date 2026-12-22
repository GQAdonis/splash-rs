//! Distinguish HTTP policy, document and codec failures by the observed
//! guard and its operands. Do not infer a safe decode boundary from a 400.
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{FrameType, ImageLimit, MediaEvent, Observation as Event};

use super::super::{evidence, fixtures, sha256};
use super::{Checks, Context, Fault, Observer, RECORD, Request, Result, inputs, live, recovery, released};

const CASES: usize = 10;
const MONITOR: Fault = Fault::Blocked("missing independent media coverage");

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Coverage {
    pid: u32,
    index: usize,
    start_ns: u64,
    end_ns: u64,
    lost: u64,
    network: u64,
    reads: u64,
    launches: u64,
    reaped: u64,
    fallback: u64,
    rasters: u64,
    scales: u64,
    temporary: u64,
    peak_bytes: u64,
    // Only the worker's page count and the combined-work case require
    // separate branch observations beyond the gateway and core callbacks.
    page_count: Option<u64>,
    work_rejected: Option<bool>,
}

fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MONITOR)?
        .as_nanos().try_into().map_err(|_| MONITOR)
}

async fn coverage(ctx: &Context, index: usize, start_ns: u64) -> Result<(Coverage, [u8; 32])> {
    let end_ns = now()?;
    let root = ctx.scratch.clone();
    tokio::task::spawn_blocking(move || {
        let pid = std::process::id();
        let window = json!({"pid":pid, "index":index, "start_ns":start_ns, "end_ns":end_ns});
        let partial = root.join(format!("media-reject-{index}.partial"));
        evidence::create(&partial, &serde_json::to_vec(&window).map_err(|_| MONITOR)?)?;
        let publish = root.join(format!("media-reject-{index}-window.json"));
        std::fs::hard_link(partial, publish).map_err(|_| MONITOR)?;
        let path = root.join(format!("media-reject-{index}-os.json"));
        let until = Instant::now() + Duration::from_secs(5);
        while !path.try_exists().map_err(|_| MONITOR)? {
            if Instant::now() >= until {
                return Err(MONITOR);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let meta = path.symlink_metadata().map_err(|_| MONITOR)?;
        if !meta.is_file() || !meta.permissions().readonly() {
            return Err(MONITOR);
        }
        let data = fixtures::read(&path, 4096)?;
        let proof: Coverage = serde_json::from_slice(&data).map_err(|_| MONITOR)?;
        if proof.pid != pid || proof.index != index || start_ns >= end_ns
            || proof.start_ns > start_ns || proof.end_ns < end_ns || proof.end_ns > now()?
        {
            return Err(MONITOR);
        }
        Ok((proof, sha256(&data)))
    }).await.map_err(|_| MONITOR)?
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
    rasters: usize,
    // IDs and measurement units are in docs/verification/media-inputs.md.
    guards: Vec<(u8, u64, u64)>,
    actual: u64,
    maximum: u64,
    proof: Option<Coverage>,
    os_sha256: Option<[u8; 32]>,
    recovered: bool,
}

fn guards(request: &Request) -> Vec<(u8, u64, u64)> {
    let mut guards = Vec::new();
    for admission in &request.admission {
        if let AdmissionState::FileReferenceRejected { message, part, file_id, file_url } = admission.state {
            let id = match (message, part, file_id, file_url) {
                (0, 1, false, true) => 3,
                (0, 1, true, false) => 4,
                _ => 0,
            };
            guards.push((id, 1, 0));
        }
    }
    for (_, event) in &request.core {
        if let Event::Media(MediaEvent::Rejected { index, limit, actual, maximum }) = event {
            let id = match limit {
                ImageLimit::Aspect => 5,
                ImageLimit::SourceBytes => 6,
                ImageLimit::SourcePixels => 7,
                ImageLimit::JpegScans => 8,
                ImageLimit::JpegWork => 9,
                ImageLimit::EncodedBytes => 0,
            };
            guards.push((if *index == 0 { id } else { 0 }, *actual, *maximum));
        }
    }
    guards
}

async fn observe(ctx: &Context, service: &live::Live<'_>, index: usize) -> Result<Row> {
    let input = inputs::prepare(ctx, index).await?;
    let size = input.body.len();
    let before = service.observer.snapshot()?.dispatches();
    let start = now()?;
    let wire = service.open_bytes(input.body).await?.finish().await?;
    let request = released(service, &wire).await?;
    let after = service.observer.snapshot()?.dispatches();
    let proof = coverage(ctx, index, start).await;
    let envelope = wire.json()?;
    let code = envelope.pointer("/error/code").and_then(Value::as_str);
    let message = envelope.pointer("/error/message").and_then(Value::as_str);
    let mut seen = guards(&request);
    let (proof, os_sha256) = match proof {
        Ok((proof, hash)) => (Some(proof), Some(hash)),
        Err(Fault::Blocked(_)) => (None, None),
        Err(failure) => return Err(failure),
    };
    if index == 0 {
        if let Some(count) = proof.as_ref().and_then(|p| p.page_count) {
            seen.push((1, count, 64));
        }
    } else if index == 1 && message == Some("invalid PDF document") {
        seen.push((2, 0, 0));
    }
    let reserved = request.admission.iter().find_map(|event| match event.state {
        AdmissionState::Reserved { bytes, total } if total == size && bytes == size => Some(bytes),
        _ => None,
    }).ok_or(RECORD)?;
    let released = request.admission.iter().find_map(|event| match event.state {
        AdmissionState::Released { bytes, total: 0 } => Some(bytes),
        _ => None,
    }).ok_or(RECORD)?;
    Ok(Row {
        index, effective_sha256:service.effective_sha256,
        status:wire.status,
        reason:code == Some("invalid_request_error") && message == Some(input.reason.as_str()),
        reserved, released, dispatches:after.checked_sub(before).ok_or(RECORD)?,
        submissions:request.core.iter().filter(|(_, event)| matches!(event, Event::Submitted { .. })).count(),
        pixel_frames:request.count(FrameType::ImagePixels) + request.count(FrameType::PixelsRequest),
        renders:request.renders.len(),
        rasters:request.core.iter().filter(|(_, event)| matches!(event, Event::Media(MediaEvent::Raster { .. }))).count(),
        guards:seen, actual:input.actual, maximum:input.maximum, proof, os_sha256, recovered:false,
    })
}

fn check(row: &Row, index: usize, checks: &mut Checks) -> Result<()> {
    checks.require(row.index == index && row.status == 400 && row.reason, "wrong media refusal")?;
    checks.require(row.dispatches == 0 && row.submissions == 0 && row.pixel_frames == 0
        && row.renders == 0 && row.rasters == 0, "media expansion or dispatch after refusal")?;
    checks.require(row.reserved > 0 && row.reserved == row.released, "media reservation leak")?;
    checks.witness(row.proof.is_some() && row.os_sha256.is_some(), "missing media host observation")?;
    let proof = row.proof.as_ref().ok_or(MONITOR)?;
    let workers = u64::from(index == 0);
    checks.require(proof.network == 0 && proof.reads == 0 && proof.fallback == 0
        && proof.rasters == 0 && proof.scales == 0 && proof.temporary == 0
        && proof.launches <= workers && proof.reaped == proof.launches, "unsafe media refusal")?;
    checks.witness(proof.index == index && proof.lost == 0 && proof.peak_bytes > 0
        && proof.launches == workers, "incomplete media host coverage")?;
    if index == 9 {
        checks.witness(proof.work_rejected.is_some(), "missing independent JPEG work witness")?;
        checks.require(proof.work_rejected == Some(true), "JPEG work guard bypassed")?;
    }
    checks.witness(!row.guards.is_empty(), "missing media guard observation")?;
    let guard = [1, 2, 3, 4, 5, 6, 7, 7, 8, 9].get(index).copied().ok_or(RECORD)?;
    checks.require(row.guards == [(guard, row.actual, row.maximum)], "wrong media guard or operands")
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
