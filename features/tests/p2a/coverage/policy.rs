//! Close the SCHEMA-1 policy subinterval of the command-wide observer.
use std::path::Path;
use std::sync::atomic::Ordering;

use serde::Deserialize;
use serde_json::{Value, json};

use super::{ACTIVE, Event, Fault, MISSING, Result, Source, files, hex, now};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Network {
    source: Source,
    arm: String,
    ready: String,
    end: String,
    start_ns: u64,
    end_ns: u64,
    connections: u64,
    dns: u64,
    denied: u64,
    descendants: bool,
    all_lookups: bool,
    all_attempts: bool,
    all_denials: bool,
    lost: u64,
    unknown: u64,
}

pub(in crate::p2a) fn observe(start_ns: u64, end_ns: u64) -> Result<Value> {
    let session = ACTIVE.get().ok_or(MISSING)?;
    if start_ns < session.start_ns || start_ns >= end_ns {
        return Err(MISSING);
    }
    let window = json!({
        "arm":session.arm, "ready":session.ready, "start_ns":start_ns, "end_ns":end_ns,
    });
    let end = files::publish(&session.dir, "policy-end.json", window)?;
    let raw = files::response(&session.dir, "policy-os.json")?;
    let report: Network = serde_json::from_slice(&raw).map_err(|_| MISSING)?;
    if report.source != session.source || report.arm != session.arm
        || report.ready != session.ready || report.end != end
    {
        return Err(MISSING);
    }
    let recorded = session.send(Event::Policy(hex(&raw)));
    if report.connections != 0 || report.dns != 0 || report.denied != 0 {
        session.egress_violation.store(true, Ordering::Relaxed);
        return Err(Fault::Fail("external schema fetch attempted"));
    }
    recorded?;
    if report.start_ns < session.source.start_ns || report.start_ns > start_ns
        || report.end_ns < end_ns || report.end_ns > now()? || report.lost != 0
        || report.unknown != 0 || !report.descendants || !report.all_lookups
        || !report.all_attempts || !report.all_denials
    {
        return Err(MISSING);
    }
    Ok(json!({
        "window":{"pid":session.source.pid, "start_ns":start_ns, "end_ns":end_ns},
        "start_ns":report.start_ns, "end_ns":report.end_ns,
        "attempts":report.connections, "dns":report.dns, "denied":report.denied, "lost":report.lost,
    }))
}

pub(super) fn parent(dir: &Path, digest: &str) -> Result<()> {
    let raw = files::read(&dir.join("policy-os.json"), true)?;
    let report: Network = serde_json::from_slice(&raw).map_err(|_| MISSING)?;
    if hex(&raw) != digest || hex(&files::read(&dir.join("policy-end.json"), false)?) != report.end {
        return Err(MISSING);
    }
    Ok(())
}
