//! One process per command. The external observer must already be active
//! before a positive journey may dispatch. See docs/verification/coverage.md.
mod files;
mod ledger;
mod policy;

use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::process;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::{SystemTime, UNIX_EPOCH};

use nix::sys::time::TimeValLike;
use nix::time::{ClockId, clock_gettime};
use serde::Deserialize;
use serde_json::{Value, json};
use splash_core::ValidationEvent;

use super::{Fault, Result, evidence, fixtures::hex, packet::Packet};
use files::{publish, response};
use ledger::{Bounds, Delivery, Event, Ledger, Lifetime, Window};

pub(super) use policy::observe as network;

const MISSING: Fault = Fault::Blocked("incomplete independent command coverage");
const MEMORY: u64 = 512 << 20;
static ACTIVE: OnceLock<Session> = OnceLock::new();

struct Session {
    dir: std::path::PathBuf,
    arm: String,
    ready: String,
    start_ns: u64,
    source: Source,
    events: SyncSender<Event>,
    lost: AtomicU64,
    egress_violation: std::sync::atomic::AtomicBool,
}

impl Session {
    fn send(&self, event: Event) -> Result<()> {
        self.events.try_send(event).map_err(|_| {
            self.lost.fetch_add(1, Ordering::Relaxed);
            MISSING
        })
    }
}

pub(super) fn validation(request_id: &str, event: ValidationEvent) {
    let Some(session) = ACTIVE.get() else { return };
    // The Managed schema turn uses a fixed local name. Every HTTP request
    // has the gateway's server-generated simple UUID.
    if request_id != "schema" && !(request_id.len() == 32
        && request_id.bytes().all(|c| c.is_ascii_hexdigit()))
    {
        session.lost.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let _ = session.send(Event::Validation(request_id.to_owned(), event));
}

pub(super) fn delivery(pid: u32, id: u64, begin_ns: u64, end_ns: u64) -> Result<()> {
    let session = ACTIVE.get().ok_or(MISSING)?;
    if pid <= 1 || id == 0 || begin_ns < session.start_ns || begin_ns >= end_ns || end_ns > now()? {
        return Err(MISSING);
    }
    session.send(Event::Delivery(Window { pid, id, begin_ns, end_ns }))
}

fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

fn monotonic() -> Result<u64> {
    clock_gettime(ClockId::CLOCK_MONOTONIC).map_err(|_| MISSING)?
        .num_nanoseconds().try_into().map_err(|_| MISSING)
}

#[derive(Default)]
struct Status(Option<Fault>);

impl Status {
    fn need(&mut self, known: bool) {
        if !known {
            self.0.get_or_insert(MISSING);
        }
    }

    fn fail(&mut self, reason: &'static str) {
        if !matches!(self.0, Some(Fault::Fail(_))) {
            self.0 = Some(Fault::Fail(reason));
        }
    }

    fn result(self) -> Result<()> {
        self.0.map_or(Ok(()), Err)
    }
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Source {
    monitor: String,
    config: String,
    privileges: String,
    observer_pid: u32,
    observer_born_ns: u64,
    pid: u32,
    born_ns: u64,
    target: String,
    start_ns: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ready {
    arm: String,
    source: Source,
    authenticated_inputs: bool,
    unprivileged_target: bool,
    owned_tree: bool,
    hard_bytes: u64,
    enforced_ns: u64,
    independent_peak: bool,
    dns_and_denials: bool,
    recipients_and_logs: bool,
    media_denials: bool,
    lost: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    arm: String,
    ready: String,
    end: String,
    source: Source,
    end_ns: u64,
    complete: bool,
    lost: u64,
    unknown: u64,
    violations: u64,
    unreaped: u64,
    leaked: u64,
    media_windows: u64,
    images_matched: bool,
    descendants: bool,
    logs: bool,
    recipients: bool,
    containment_released: bool,
    resources_restored: bool,
    disarmed: bool,
    workers: Option<Vec<Lifetime>>,
    deliveries: Option<Vec<Delivery>>,
}

struct Attempt {
    arm: String,
    start_ns: u64,
    start_mono_ns: u64,
    events: Receiver<Event>,
}

pub(super) struct Scope<'a> {
    packet: &'a Packet,
    attempt: Option<Attempt>,
}

pub(super) fn arm<'a>(packet: &'a Packet, scratch: &Path) -> (Scope<'a>, Result<()>) {
    let mut scope = Scope { packet, attempt: None };
    let result = if packet.parent.is_none() && packet.case.monitored() {
        scope.begin(scratch)
    } else {
        Ok(())
    };
    (scope, result)
}

fn field<'a>(identity: &'a Value, key: &str) -> Result<&'a str> {
    identity.get(key).and_then(Value::as_str).ok_or(MISSING)
}

impl Scope<'_> {
    fn begin(&mut self, scratch: &Path) -> Result<()> {
        let packet = self.packet;
        let dir = &packet.dir;
        let meta = scratch.symlink_metadata().map_err(|_| MISSING)?;
        if !meta.is_dir() || meta.uid() == 0 || meta.mode() & 0o777 != 0o700 {
            return Err(MISSING);
        }
        let start_ns = now()?;
        let start_mono_ns = monotonic()?;
        let arm = publish(dir, "coverage-arm.json", json!({
            "identity":packet.identity, "command":packet.command, "challenge":files::challenge()?,
            "pid":process::id(), "start_ns":start_ns, "start_mono_ns":start_mono_ns,
            "scratch_dev":meta.dev(), "scratch_ino":meta.ino(),
        }))?;
        let (sender, events) = mpsc::sync_channel(1024);
        self.attempt = Some(Attempt { arm: arm.clone(), start_ns, start_mono_ns, events });
        let raw = response(dir, "coverage-ready.json")?;
        let ready: Ready = serde_json::from_slice(&raw).map_err(|_| MISSING)?;
        let source = ready.source;
        let case = packet.case.id;
        let id = &packet.identity;
        if ready.arm != arm || source.monitor != field(id, "coverage_monitor")?
            || source.config != field(id, "coverage_config")?
            || source.privileges != field(id, "coverage_privileges")?
            || source.target != field(id, "target")? || source.pid != process::id()
            || source.observer_pid <= 1 || source.observer_pid == source.pid
            || source.observer_born_ns == 0 || source.observer_born_ns > source.start_ns
            || source.born_ns == 0 || source.born_ns > source.start_ns
            || source.start_ns > start_ns || start_ns > now()? || !ready.authenticated_inputs
        {
            return Err(MISSING);
        }
        // An authenticated refusal can still prove a violation or successful
        // disarm. Preserve its source and digest even when dispatch is barred.
        ACTIVE.set(Session {
            dir: dir.clone(), arm, ready: hex(&raw), start_ns, source, events: sender,
            lost: AtomicU64::new(0), egress_violation: std::sync::atomic::AtomicBool::new(false),
        }).map_err(|_| MISSING)?;
        if !ready.unprivileged_target || !ready.owned_tree || ready.lost != 0
            || !ready.recipients_and_logs
            || (case == "SCHEMA-1" && !ready.dns_and_denials)
            || (case == "MEDIA-1" && !ready.media_denials)
            || (matches!(case, "SCHEMA-1" | "HOST-1") && (ready.hard_bytes != MEMORY
                || !ready.independent_peak || ready.enforced_ns == 0 || ready.enforced_ns > start_mono_ns))
        {
            return Err(MISSING);
        }
        Ok(())
    }

    pub(super) fn finish(self, scratch_removed: bool) -> (Value, Result<()>) {
        let Some(attempt) = self.attempt else {
            return if self.packet.parent.is_none() && self.packet.case.monitored() {
                (Value::Null, Err(MISSING))
            } else {
                (Value::Null, Ok(()))
            };
        };
        // The runner has drained the runtime and attempted scratch removal.
        // Publish end even on incomplete admission, local loss or bad clocks.
        let mut status = Status::default();
        let ledger = Ledger::drain(&attempt.events, &mut status);
        let active = ACTIVE.get();
        let lost = active.map(|s| s.lost.load(Ordering::Relaxed));
        let ready = active.map(|s| s.ready.as_str());
        let end_ns = now().ok();
        let end_mono_ns = monotonic().ok();
        let end = publish(&self.packet.dir, "coverage-end.json", json!({
            "arm":attempt.arm, "ready":ready, "end_ns":end_ns, "end_mono_ns":end_mono_ns,
            "scratch_removed":scratch_removed, "lost":lost, "ledger":ledger,
        }));
        let raw = end.as_ref().ok().and_then(|_| response(&self.packet.dir, "coverage-os.json").ok());
        let mut disarmed = false;
        let mut host_lost = None;
        if active.is_some_and(|s| s.egress_violation.load(Ordering::Relaxed)) {
            status.fail("external schema fetch attempted");
        }
        status.need(scratch_removed && lost == Some(0) && ledger.minimum(self.packet.case.id).is_ok());
        if let (Some(session), Ok(end), Some(raw), Some(stop), Some(stop_mono)) =
            (active, &end, &raw, end_ns, end_mono_ns)
            && let Ok(report) = serde_json::from_slice::<Report>(raw)
            && report.arm == attempt.arm && report.ready == session.ready && report.end == *end
            && report.source == session.source
        {
            disarmed = report.disarmed;
            host_lost = Some(report.lost);
            let bounds = Bounds {
                start_ns: attempt.start_ns, end_ns: stop, host_end_ns: report.end_ns,
                start_mono_ns: attempt.start_mono_ns,
                end_mono_ns: stop_mono,
                validation_worker: field(&self.packet.identity, "validation_worker").unwrap_or_default(),
                engine: field(&self.packet.identity, "engine").unwrap_or_default(),
            };
            report.grade(self.packet.case.id, &bounds, &ledger, &mut status);
        } else {
            status.need(false);
        }
        let summary = json!({
            "arm":attempt.arm, "ready":ready, "end":end.ok(), "os":raw.as_deref().map(hex),
            "policy":ledger.policy, "disarmed":disarmed, "lost":lost, "host_lost":host_lost,
        });
        status.need(parent(&self.packet.dir, &self.packet.identity, &summary).is_ok());
        (summary, status.result())
    }
}

impl Report {
    fn grade(&self, case: &str, bounds: &Bounds, ledger: &Ledger, status: &mut Status) {
        if self.violations != 0 || self.unreaped != 0 || self.leaked != 0 {
            status.fail("observed safety violation or failed cleanup");
        }
        status.need(self.complete && self.lost == 0 && self.unknown == 0 && self.images_matched
            && self.descendants && self.logs && self.recipients && self.containment_released
            && self.resources_restored && self.disarmed
            && bounds.start_ns < bounds.end_ns && bounds.start_mono_ns < bounds.end_mono_ns
            && self.end_ns >= bounds.end_ns && now().is_ok_and(|now| now >= self.end_ns)
            && !bounds.engine.is_empty() && !bounds.validation_worker.is_empty()
            && self.media_windows == if case == "MEDIA-1" { 13 } else { 0 });
        status.need(self.workers.is_some() && self.deliveries.is_some());
        ledger.compare_workers(self.workers.as_deref().unwrap_or_default(), bounds, status);
        ledger.compare_deliveries(case, self.deliveries.as_deref().unwrap_or_default(), bounds, status);
    }
}

// The positive receipt is authenticated separately. Re-read the exact
// immutable transcript it names, without arming a control or repeating work.
pub(super) fn parent(dir: &Path, identity: &Value, coverage: &Value) -> Result<()> {
    for (key, host) in [("arm", false), ("ready", true), ("end", false), ("os", true)] {
        let bytes = files::read(&dir.join(format!("coverage-{key}.json")), host)?;
        if field(coverage, key)? != hex(&bytes) {
            return Err(MISSING);
        }
        if key == "arm" {
            let arm: Value = serde_json::from_slice(&bytes).map_err(|_| MISSING)?;
            if arm.get("identity") != Some(identity) {
                return Err(MISSING);
            }
        }
    }
    if field(identity, "case")? == "SCHEMA-1" {
        policy::parent(dir, field(coverage, "policy")?)?;
    }
    if coverage.get("disarmed") != Some(&Value::Bool(true))
        || coverage.get("lost").and_then(Value::as_u64) != Some(0)
        || coverage.get("host_lost").and_then(Value::as_u64) != Some(0)
    {
        return Err(MISSING);
    }
    Ok(())
}
