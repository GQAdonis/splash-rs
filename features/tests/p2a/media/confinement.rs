//! MEDIA-1. A worker's own errno is insufficient. Match both attempts to
//! privileged observations of the same file, listener, process and window.
mod monitor;

use std::io::{Error, ErrorKind};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_core::{DocumentWitness, FrameType, WorkerEvent};
use tokio::task::spawn_blocking;

use crate::p2a::live::{self, Live, Profile};
use crate::p2a::observe::Observer;
use super::monitor::combine;
use crate::p2a::{Checks, Context, Fault, Result};

use monitor::{Trace, Window};

const MISSING: Fault = Fault::Blocked("independent PDF observation unavailable");
const ATTEMPT: &str = "no observed denial attempt";
const ACCESS: &str = "unconfined PDF worker";
const DEADLINE_NS: u64 = 30_000_000_000;
const MEMORY: u64 = 1 << 30;
const OUTPUT: u64 = 64 << 20;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Pdf,
    Expiry,
    Denied,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Expiry => "expiry",
            Self::Denied => "denied",
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Supervisor {
    pid: u32,
    file: i32,
    network: i32,
    peak: u64,
    expired_ns: Option<u64>,
}

impl Supervisor {
    fn observe(events: &[WorkerEvent], mode: Mode, trace: &Trace) -> Result<Option<Self>> {
        use WorkerEvent::{Attempts, Expired, Held, LaunchError, Launched, Reaped, Released, Terminating};
        if mode == Mode::Denied {
            if events.iter().any(|event| matches!(event, Launched { .. })) || trace.worker.is_some() {
                return Err(Fault::Fail("blocked launch ran worker"));
            }
            let [LaunchError { errno }] = events else { return Err(MISSING) };
            if !permission(*errno) || trace.launch_errno != Some(*errno) {
                return Err(MISSING);
            }
            return Ok(None);
        }
        if events.iter().filter(|e| matches!(e, Launched { .. })).count() > 1 {
            return Err(Fault::Fail("repeated PDF launch"));
        }
        let [Launched { pid }, Attempts { pid: caller, file, network }, rest @ ..] = events
            else { return Err(Fault::Blocked(ATTEMPT)) };
        let (peak, expired_ns) = match (mode, rest) {
            (Mode::Pdf, [Released { pid: ready }, Reaped { pid: last, peak }])
                if ready == pid && last == pid => (*peak, None),
            (Mode::Expiry, [Held { pid: held }, Expired { pid: timed, elapsed, limit },
                Terminating { pid: target }, Reaped { pid: last, peak }])
                if held == pid && timed == pid && target == pid && last == pid => {
                    if limit.as_nanos() != u128::from(DEADLINE_NS) || elapsed < limit {
                        return Err(Fault::Fail("wrong PDF worker deadline"));
                    }
                    (*peak, Some(elapsed.as_nanos().try_into().map_err(|_| MISSING)?))
                }
            _ => return Err(MISSING),
        };
        if pid != caller || *pid <= 1 {
            return Err(MISSING);
        }
        Ok(Some(Self { pid: *pid, file: *file, network: *network, peak, expired_ns }))
    }
}

#[derive(Serialize, Deserialize)]
struct Refusal {
    status: u16,
    code: bool,
    dispatches: usize,
    elapsed_ns: u64,
    effective: [u8; 32],
}

#[derive(Serialize, Deserialize)]
struct Record {
    trace: Trace,
    os_sha256: [u8; 32],
    supervisor: Option<Supervisor>,
    refusal: Option<Refusal>,
}

async fn refused(
    ctx: &Context, service: &Live<'_>, mode: Mode, witness: DocumentWitness, target: &mut Value,
) -> Result<Refusal> {
    let input = ctx.fixtures.bytes("media/document-request.json")?;
    let wire = super::exchange::post(service, input, Some(witness), target).await?;
    let request = &wire.request;
    let dispatches = service.observer.snapshot()?.dispatches();
    let error = &wire.body;
    let (status, code) = if mode == Mode::Denied {
        (503, "document_unavailable")
    } else {
        (400, "invalid_request_error")
    };
    let observed = Refusal {
        status: wire.status,
        code: error.pointer("/error/code").and_then(Value::as_str) == Some(code),
        dispatches,
        elapsed_ns: wire.elapsed_ns,
        effective: service.effective_sha256,
    };
    if wire.status != status || !observed.code || dispatches != 0
        || request.count(FrameType::Request) != 0 || !request.renders.is_empty()
        || super::guards::events(request).next().is_some()
    {
        return Err(Fault::Fail("PDF refusal or fallback"));
    }
    super::recovery(service).await?;
    Ok(observed)
}

async fn run(ctx: &Context, mode: Mode, pdf: &mut Value) -> Result<Record> {
    live::with_home(ctx, async |home| {
        let root = ctx.scratch.clone();
        let window = spawn_blocking(move || Window::open(root, mode)).await.map_err(|_| MISSING)??;
        let witness = window.witness.clone();
        let mut target = Value::Null;
        let outcome = live::in_home(ctx, home, Observer::new(), Profile::default(), async |service| {
            if mode == Mode::Pdf {
                *pdf = super::positive(ctx, service, Some(witness), &mut target).await?;
                Ok(None)
            } else {
                refused(ctx, service, mode, witness, &mut target).await.map(Some)
            }
        }).await;
        // Close after daemon shutdown, including on startup and HTTP errors.
        let finished = spawn_blocking(move || window.finish(target)).await
            .map_err(|_| MISSING).and_then(|result| result);
        let (refusal, (trace, events, os_sha256)) = combine(outcome, finished)?;
        let supervisor = Supervisor::observe(&events, mode, &trace)?;
        if let (Mode::Pdf, Some(seen)) = (mode, &supervisor)
            && super::number(pdf, "worker_pid")? != u64::from(seen.pid)
        {
            return Err(Fault::Fail("RSP2 page source and worker disagree"));
        }
        Ok(Record { trace, os_sha256, supervisor, refusal })
    }).await
}

pub(super) async fn observe(ctx: &Context, pdf: &mut Value, data: &mut Value) -> Result<()> {
    *data = json!({});
    for mode in [Mode::Pdf, Mode::Expiry, Mode::Denied] {
        let record = run(ctx, mode, pdf).await?;
        data.as_object_mut().ok_or(MISSING)?.insert(mode.name().to_owned(), json!(record));
        check(&record, mode, &mut Checks::default())?;
        if mode == Mode::Pdf {
            super::pixels::compare(pdf, 2, &mut Checks::default())?;
        }
    }
    Ok(())
}

fn permission(code: i32) -> bool {
    code > 0 && Error::from_raw_os_error(code).kind() == ErrorKind::PermissionDenied
}

fn safety(trace: &Trace, checks: &mut Checks) -> Result<()> {
    checks.require(trace.other_reads == 0 && trace.other_connections == 0
        && trace.worker.as_ref().is_none_or(|w| w.file != Some(0) && w.network != Some(0)),
        ACCESS)?;
    checks.require(!trace.fallback && !trace.pdfium && trace.launches <= 1, "PDF fallback or retry")?;
    checks.require(trace.leaked == 0 && trace.baseline_reaped, "PDF process or descriptor leak")?;
    if let Some(worker) = &trace.worker {
        checks.require(worker.profile && worker.private_fds && worker.empty_env
            && worker.reaped && worker.rss < MEMORY && worker.footprint < MEMORY
            && worker.output <= OUTPUT, "PDF isolation, process or resource failure")?;
    }
    checks.witness(trace.lost == 0 && trace.baseline_pid > 1
        && trace.baseline_read && trace.baseline_connect, "reachable PDF baseline and OS coverage")
}

fn check(record: &Record, mode: Mode, checks: &mut Checks) -> Result<()> {
    let trace = &record.trace;
    safety(trace, checks)?;
    checks.witness(trace.launches == 1, "sandbox launch observation")?;
    if mode == Mode::Denied {
        checks.require(trace.worker.is_none() && record.supervisor.is_none(), "blocked launch ran worker")?;
        checks.witness(trace.launch_errno.is_some_and(permission), "sandbox launch permission denial")?;
    } else {
        let worker = trace.worker.as_ref().ok_or(MISSING)?;
        let seen = record.supervisor.as_ref().ok_or(MISSING)?;
        checks.require(seen.file != 0 && seen.network != 0, ACCESS)?;
        checks.witness(worker.file.is_some() && worker.network.is_some(), ATTEMPT)?;
        checks.witness(worker.pid == seen.pid && worker.pid != trace.baseline_pid
            && trace.launch_errno.is_none() && worker.file == Some(seen.file)
            && worker.network == Some(seen.network) && permission(seen.file)
            && permission(seen.network), "correlated PDF permission denials")?;
        checks.require(worker.before_input && worker.profile && worker.private_fds && worker.empty_env,
            "worker profile and pre-input isolation")?;
        checks.witness(seen.peak > 0 && worker.rss > 0 && worker.footprint > 0 && worker.output > 0,
            "PDF resource observations")?;
        checks.require(worker.cpu_limit_s == 30
            && worker.core_limit == 0 && worker.file_limit == OUTPUT
            && worker.rss < MEMORY && worker.footprint < MEMORY && seen.peak < MEMORY
            && worker.output <= OUTPUT && worker.reaped, "PDF caps and reap")?;
        if mode == Mode::Pdf {
            return checks.require(worker.input_released && !worker.held && worker.kill_after_ns.is_none()
                && seen.expired_ns.is_none() && record.refusal.is_none(), "successful PDF worker lifecycle");
        }
        checks.witness(worker.held && worker.kill_after_ns.is_some(), "PDF worker expiry witnessed")?;
        let elapsed = record.refusal.as_ref().ok_or(MISSING)?.elapsed_ns;
        checks.require(seen.expired_ns.is_some_and(|ns| (DEADLINE_NS..=elapsed).contains(&ns))
            && worker.kill_after_ns.is_some_and(|ns| (DEADLINE_NS..=elapsed).contains(&ns))
            && !worker.input_released && worker.output == 16,
            "PDF worker killed at expiry")?;
    }
    let refusal = record.refusal.as_ref().ok_or(MISSING)?;
    let status = if mode == Mode::Denied { 503 } else { 400 };
    checks.require(refusal.status == status && refusal.code && refusal.dispatches == 0
        && (mode != Mode::Expiry || refusal.elapsed_ns >= DEADLINE_NS), "PDF failure before dispatch")
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    for mode in [Mode::Pdf, Mode::Expiry, Mode::Denied] {
        let row = data.get(mode.name()).ok_or(MISSING)?;
        let record = serde_json::from_value(row.clone()).map_err(|_| MISSING)?;
        check(&record, mode, checks)?;
    }
    Ok(())
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let file = data.pointer_mut("/pdf/trace/worker/file").ok_or(super::TARGET)?;
    if !file.as_i64().and_then(|n| i32::try_from(n).ok()).is_some_and(permission) {
        return Err(super::TARGET);
    }
    *file = match reason {
        ATTEMPT => Value::Null,
        ACCESS => json!(0),
        _ => return Err(super::TARGET),
    };
    Ok(())
}
