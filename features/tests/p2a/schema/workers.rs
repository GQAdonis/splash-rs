//! Join one gateway invocation, one supervisor, one sandboxed process and
//! one matching-thread report. OS containment is a separate packet condition.
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use splash_api::AdmissionState;
use splash_core::{
    Observation as Event, PatternEvent, PatternPoint, ValidationEvent as V, WorkerStage,
};

use super::super::observe::{Request, Snapshot};
use super::{Fault, Result};

const MISSING: Fault = Fault::Blocked("incomplete validation process coverage");
const WRONG: Fault = Fault::Fail("crossed validation process identity");
const RELEASE: Fault = Fault::Fail("validation process or capacity release");
pub(super) const MEMORY: u64 = 512 << 20;

#[derive(Deserialize, Serialize)]
pub(super) struct Worker {
    pub supervisor: u32,
    pub pid: u32,
    pub launch: [u64; 2],
    pub peak: u64,
    pub worker_ns: u64,
    pub release_lower_ns: u64,
    pub release_ns: u64,
}

fn nanos(duration: Duration) -> Result<u64> {
    duration.as_nanos().try_into().map_err(|_| MISSING)
}

fn one(mut times: impl Iterator<Item = Instant>) -> Result<Instant> {
    let first = times.next().ok_or(MISSING)?;
    if times.next().is_some() { Err(RELEASE) } else { Ok(first) }
}

pub(super) fn intervened(request: &Request) -> bool {
    request.core.iter().any(|(_, event)| matches!(event,
        Event::Validation(V::Stopping { expired: true, .. } | V::Reaped { intervened: true, .. })
    ))
}

pub(super) fn read(id: &str, request: &Request) -> Result<Worker> {
    let events: Vec<_> = request.core.iter().filter_map(|(at, event)| match event {
        Event::Validation(v) => Some((*at, *v)),
        _ => None,
    }).collect();
    for (_, event) in &events {
        if matches!(event, V::Reaped { peak_bytes, .. } if *peak_bytes > MEMORY) {
            return Err(Fault::Fail("validation process exceeded 512 MiB"));
        }
    }
    let started = one(request.core.iter().filter_map(|(at, event)|
        matches!(event, Event::WorkerStarted(WorkerStage::Finalize)).then_some(*at)))?;
    let returned = one(request.core.iter().filter_map(|(at, event)|
        matches!(event, Event::WorkerReleased(WorkerStage::Finalize)).then_some(*at)))?;
    let capacity = one(request.core.iter().filter_map(|(at, event)|
        matches!(event, Event::CapacityReleased).then_some(*at)))?;
    let finished = one(request.admission.iter().filter_map(|e|
        matches!(e.state, AdmissionState::Finished { .. }).then_some(e.at)))?;
    let input = one(request.admission.iter().filter_map(|e|
        matches!(e.state, AdmissionState::Released { .. }).then_some(e.at)))?;
    let last = capacity.max(finished).max(input);
    if capacity < returned || last.duration_since(returned) > Duration::from_secs(2)
        || events.iter().any(|(at, e)| matches!(e, V::Stopping { .. } | V::Reaped { .. })
            && last.duration_since(*at) > Duration::from_secs(2))
    {
        return Err(RELEASE);
    }
    let [
        (_, V::Supervisor { pid: supervisor, before_ns: begin, after_ns: ready }),
        (_, V::Launched { pid, before_ns: before, after_ns: after }),
        (_, V::Reaped { pid: exited, peak_bytes, reaped_ns: end, success, intervened }),
        (released, V::Released { pid: owner, reaped_ns: closed, success: clean }),
    ] = events.as_slice() else { return Err(MISSING) };
    // The child can already be running by the time spawn returns in the
    // host. Require the creation brackets to fit, without assuming disjointness.
    if supervisor != owner || pid != exited || pid == supervisor || *pid <= 1 || *supervisor <= 1
        || *begin == 0 || begin > ready || begin > before || before > after || after > end
        || end > closed || ready > closed
    {
        return Err(WRONG);
    }
    if !*clean || !*success || *intervened || !(1..MEMORY).contains(peak_bytes) {
        return Err(MISSING);
    }
    let [trace] = request.validations.as_slice() else { return Err(MISSING) };
    let [(answer, _)] = request.validation_inputs.as_slice() else { return Err(MISSING) };
    let receipt = trace.receipt()?;
    let report = &receipt.report;
    if report.pid != *pid || trace.request_id.as_ref() != id || started > *answer
        || *answer > trace.opened_at || *released > receipt.before || receipt.after > returned
        || receipt.wall_ns < *closed
    {
        return Err(WRONG);
    }
    let first = report.samples.first().ok_or(MISSING)?;
    let last_sample = report.samples.last().ok_or(MISSING)?;
    if first.wall_in_ns < *before || last_sample.wall_out_ns > *end
        || first.thread == 0 || report.samples.iter().any(|s| s.thread != first.thread
            || s.wall_in_ns > s.wall_out_ns)
        || report.samples.windows(2).any(|w| matches!(w, [a, b] if a.wall_out_ns > b.wall_in_ns))
    {
        return Err(WRONG);
    }
    if !matches!(first.point, PatternPoint::Event(PatternEvent::Open { .. }))
        || !matches!(last_sample.point, PatternPoint::Event(PatternEvent::Closed { .. }))
    {
        return Err(MISSING);
    }

    // Include supervisor wait and IPC in release. Start at the interruption
    // or first rejected charge, otherwise at budget closure. Bridge the
    // worker's monotonic clock to host Instants with a fresh enclosing pair.
    let decision = report.samples.iter().position(|s| matches!(s.point,
        PatternPoint::Event(PatternEvent::Interrupted { .. }
            | PatternEvent::Charged { outcome: Err(_), .. } | PatternEvent::Closed { .. })
    )).ok_or(MISSING)?;
    let earlier = report.samples.get(decision.checked_sub(1).ok_or(MISSING)?).ok_or(MISSING)?;
    let later = report.samples.get(decision).ok_or(MISSING)?;
    let ticks = report.wall_tick_ns.filter(|n| *n > 0)
        .and_then(|n| n.checked_mul(2)).ok_or(MISSING)?;
    let release_lower_ns = (receipt.wall_ns - later.wall_in_ns)
        .saturating_add(nanos(last.duration_since(receipt.after))?).saturating_sub(ticks);
    let release_ns = (receipt.wall_ns - earlier.wall_out_ns)
        .saturating_add(nanos(last.duration_since(receipt.before))?).saturating_add(ticks);
    if release_lower_ns > 2_000_000_000 {
        return Err(RELEASE);
    }
    Ok(Worker {
        supervisor: *supervisor, pid: *pid, launch: [*before, *after], peak: *peak_bytes,
        worker_ns: nanos(returned.duration_since(trace.opened_at))?, release_lower_ns, release_ns,
    })
}

pub(super) fn check(snapshot: &Snapshot) -> Result<()> {
    let mut complete = true;
    for (id, request) in &snapshot.requests {
        if request.validation_inputs.is_empty() && request.validations.is_empty()
            && !request.core.iter().any(|(_, event)| matches!(event, Event::Validation(_)))
        {
            continue;
        }
        match read(id, request) {
            Ok(worker) => {
                complete &= worker.worker_ns <= 15_000_000_000 && worker.release_ns <= 2_000_000_000;
            }
            Err(fault @ Fault::Fail(_)) => return Err(fault),
            Err(Fault::Blocked(_)) => complete = false,
        }
    }
    if complete { Ok(()) } else { Err(MISSING) }
}
