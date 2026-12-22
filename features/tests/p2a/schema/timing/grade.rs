//! Mutations use copies of the receipt and never invoke the daemon.
use serde_json::Value;

use super::trace::{Bounds, MONOTONIC, Pair, Search, THREAD_CPU, Trace};
use super::{Checks, Fault, MISSING, Result, Row, Timing, preflight, workers};

const SINGLE: &str = "single match overrun";
const SUM: &str = "cumulative matching overrun";
const CLOCK: &str = "wrong cumulative clock";
const LATE: &str = "late cancellation request";
const STOP: &str = "late matcher interruption";
const ACTIVE: &str = "missing active matcher evidence";

fn decode(data: &Value) -> Result<Timing> {
    serde_json::from_value(data.clone()).map_err(|_| MISSING)
}

fn late(interval: &mut Option<Bounds>, threshold: u64) -> Result<()> {
    let bounds = interval.as_mut().ok_or(MISSING)?;
    let width = bounds.hi.checked_sub(bounds.lo).ok_or(MISSING)?;
    bounds.lo = threshold + 1;
    bounds.hi = bounds.lo.checked_add(width).ok_or(MISSING)?;
    Ok(())
}

pub(in crate::p2a::schema) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let mut timing = decode(data)?;
    let [_, b, _, c, _] = timing.rows.as_mut_slice() else { return Err(MISSING) };
    let search = b.trace.searches.first_mut().ok_or(MISSING)?;
    match reason {
        SINGLE => b.accepted = true,
        SUM => c.accepted = true,
        CLOCK => c.trace.clock = MONOTONIC,
        LATE => late(&mut search.request, 16_000)?,
        STOP => late(&mut search.interruption, 40_000)?,
        ACTIVE => search.active = None,
        _ => return Err(MISSING),
    }
    *data = serde_json::to_value(timing).map_err(|_| MISSING)?;
    Ok(())
}

// A blank covers the same clock pair and callback path as its search block.
// Use the full range of live costs, not the production median or scratch
// adjustments. Include two endpoint ticks for work and two for the blank.
fn corrected(
    trace: &Trace, block: &Pair, clock: fn(&Pair) -> u64,
) -> Result<Bounds> {
    let min = trace.empty.iter().map(clock).min().ok_or(MISSING)?;
    let max = trace.empty.iter().map(clock).max().ok_or(MISSING)?;
    let guard = trace.cpu_tick.checked_mul(4).ok_or(MISSING)?;
    Ok(Bounds {
        lo: clock(block).saturating_sub(max).saturating_sub(guard),
        hi: clock(block).saturating_sub(min).saturating_add(guard),
    })
}

fn cpu(trace: &Trace, search: &Search) -> Result<Bounds> {
    let mut sum = Bounds::default();
    for block in &search.blocks {
        let inner = corrected(trace, block, |p| p.inner)?;
        let outer = corrected(trace, block, |p| p.outer)?;
        // Keep the wider envelope. The two paths share a thread clock.
        sum = sum.add(Bounds { lo: inner.lo.min(outer.lo), hi: inner.hi.max(outer.hi) })?;
    }
    Ok(sum)
}

fn rejection(row: &Row) -> bool {
    row.status == 500 && row.validation_error && !row.accepted && !row.delivered
}

fn success(row: &Row) -> bool {
    row.status == 200 && row.accepted && row.delivered && !row.validation_error
}

fn interrupted(row: &Row, checks: &mut Checks) -> Result<()> {
    let [search] = row.trace.searches.as_slice() else { return Err(MISSING) };
    let activity = search.active.as_deref().unwrap_or_default();
    let first = activity.iter().any(|p| p.before_ns < 10_000);
    let last = activity.last().is_some_and(|p|
        p.after_ns >= 10_000 && p.remaining > 0 && p.consumed + p.remaining == search.bytes);
    // Check hard failures before the activation witness. Mutating the timing
    // fields must not get credit for breaking a generic ordering predicate.
    if let Some(request) = search.request {
        checks.require(request.lo <= 16_000, LATE)?;
        checks.require(request.hi >= 10_000, "early cancellation request")?;
    }
    if let Some(stop) = search.interruption {
        checks.require(stop.lo <= 40_000, STOP)?;
    }
    let proven = first && last;
    checks.require(!proven || search.request.is_some(), "missed active cancellation")?;
    checks.require(!proven || search.interruption.is_some(), "normal return after activation")?;
    if proven || search.elapsed.lo >= 10_000 || search.outcome == 1 {
        checks.require(!row.accepted, SINGLE)?;
        checks.require(rejection(row) && search.outcome == 1, "wrong individual timeout verdict")?;
    }
    checks.witness(proven, ACTIVE)?;
    let request = search.request.ok_or(MISSING)?;
    let stop = search.interruption.ok_or(MISSING)?;
    checks.witness(request.lo >= 10_000 && request.hi <= 16_000 && stop.hi <= 40_000,
        "uncertain interruption window")?;
    // The trace parser also requires strictly ordered same-thread callbacks
    // on the same live cursor with no normal return or subsequent progress.
    checks.require(stop.hi >= request.lo, "interruption before request")?;
    checks.witness(search.interrupt_gap.is_some_and(|gap| gap.lo > 0),
        "uncertain interruption order")?;
    checks.witness(cpu(&row.trace, search)?.hi < 25_000_000, "no spare cumulative CPU")?;
    Ok(())
}

fn cumulative(row: &Row, checks: &mut Checks) -> Result<()> {
    let mut total = Bounds::default();
    let mut prior = 0;
    let mut crossing = None;
    let mut margins = true;
    for (index, search) in row.trace.searches.iter().enumerate() {
        let interval = cpu(&row.trace, search)?;
        checks.require(crossing.is_none(), "search after cumulative crossing")?;
        let before = total;
        total = total.add(interval)?;
        if total.lo > 3000 || search.total > 3000 {
            crossing = Some(index);
            checks.require(!row.accepted, SUM)?;
            checks.require(rejection(row) && search.outcome == 2, "missed cumulative rejection")?;
        }
        if search.elapsed.hi < 50_000_000 {
            checks.require((search.outcome == 2) == (search.total > 3000)
                && (search.outcome == 0 || search.outcome == 2),
                "wrong matching CPU threshold decision")?;
        }
        margins &= search.expected && search.bytes == 4096 && search.elapsed.hi < 50_000_000
            && interval.lo > 0 && interval.hi < 3000
            && (index != 0 || interval.hi <= 2750)
            && (index != 1 || (before.hi <= 3000 && total.lo >= 3250));
        prior = search.total;
    }
    if row.exact && total.hi <= 3000 && row.trace.end == 0 {
        checks.require(success(row), "in-budget cumulative rejection")?;
    }
    checks.witness(row.exact && margins && crossing == Some(1)
        && row.trace.searches.len() == 2 && prior > 3000, "missing second CPU crossing")?;
    Ok(())
}

fn healthy(row: &Row, checks: &mut Checks) -> Result<()> {
    let [search] = row.trace.searches.as_slice() else { return Err(MISSING) };
    let interval = cpu(&row.trace, search)?;
    let [wall, budget] = row.trace.limits;
    let over = interval.lo > budget * 1000 || search.elapsed.lo >= wall * 1000;
    let within = interval.hi <= budget * 1000 && search.elapsed.hi < wall * 1000;
    if over {
        checks.require(rejection(row) && matches!(search.outcome, 1 | 2),
            "accepted late recovery")?;
    }
    if within && row.exact {
        checks.require(success(row) && search.outcome == 0, "in-budget pattern rejection")?;
    }
    checks.witness(row.exact && within && search.expected && search.bytes == 4096,
        "missing in-budget pattern recovery")?;
    Ok(())
}

fn accounting(row: &Row, checks: &mut Checks) -> Result<()> {
    let trace = &row.trace;
    checks.witness(trace.cpu_tick > 0 && trace.wall_tick > 0 && trace.empty.len() == 80
        && !trace.searches.is_empty(), "incomplete matching clocks")?;
    let mut bounds = Bounds::default();
    let mut total = 0_u64;
    for search in &trace.searches {
        let interval = cpu(trace, search)?;
        bounds = bounds.add(interval)?;
        total = total.checked_add(search.charge).ok_or(MISSING)?;
        checks.require(!search.blocks.is_empty() && interval.contains(search.charge)
            && total == search.total && bounds.contains(total), "wrong matching CPU accounting")?;
        checks.require(!(row.accepted && (search.elapsed.lo >= trace.limits[0] * 1000
            || total > trace.limits[1] * 1000 || search.outcome != 0)),
            "late matching result accepted")?;
    }
    checks.require(trace.total == total, "wrong validation total")?;
    Ok(())
}

fn judge(index: usize, row: &Row, checks: &mut Checks) -> Result<()> {
    match index {
        1 => interrupted(row, checks)?,
        3 => cumulative(row, checks)?,
        _ => healthy(row, checks)?,
    }
    accounting(row, checks)
}

pub(in crate::p2a::schema) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let timing = decode(data)?;
    checks.require(!timing.failed, "pattern service failure")?;
    preflight::compare(&timing.configuration, &timing.clients, checks)?;
    let defaults = [50_000, 10_000_000];
    let single = [10, 25_000];
    let sum = [50_000, 3];
    let expected = [defaults, single, single, sum, sum];
    // Check observed failures across the full series before an uncertain
    // activation can obscure a broken recovery on the same service.
    for (index, (row, limits)) in timing.rows.iter().zip(expected).enumerate() {
        checks.require(row.trace.limits == limits, "pattern profile mismatch")?;
        checks.require(row.trace.clock == THREAD_CPU, if index == 3 { CLOCK } else { "wrong pattern clock" })?;
        checks.require(row.worker.release_lower_ns <= 2_000_000_000, "slow validation release")?;
        checks.require(row.worker.peak <= workers::MEMORY, "validation process exceeded 512 MiB")?;
        checks.require(row.prompt as u64 + u64::from(row.allowance) <= u64::from(row.context),
            "pattern context exceeded")?;
        if matches!(index, 2 | 4) {
            let previous = timing.rows.get(index - 1).ok_or(MISSING)?;
            checks.require(row.engine == previous.engine && row.effective == previous.effective
                && row.gateway != previous.gateway && row.frame != previous.frame
                && row.validation != previous.validation
                && (row.worker.pid, row.worker.launch) != (previous.worker.pid, previous.worker.launch),
                "pattern recovery identity")?;
        }
    }
    for (index, row) in timing.rows.iter().enumerate() {
        if let Err(Fault::Fail(_)) = judge(index, row, &mut Checks::default()) {
            return judge(index, row, checks);
        }
        // An uncertain activation cannot suppress independently observed
        // accounting failures. The named controls above retain precedence.
        if let Err(Fault::Fail(_)) = accounting(row, &mut Checks::default()) {
            return accounting(row, checks);
        }
        checks.require(!row.exact || row.trace.searches.iter().all(|s| s.expected),
            "search input differs from completed answer")?;
    }
    for (index, row) in timing.rows.iter().enumerate() {
        checks.witness(row.worker.worker_ns <= 15_000_000_000
            && (1..workers::MEMORY).contains(&row.worker.peak),
            "unbounded validation worker")?;
        checks.witness(row.worker.release_ns <= 2_000_000_000,
            "uncertain validation release")?;
        judge(index, row, checks)?;
        checks.witness(row.exact && row.trace.searches.iter().all(|s| s.expected),
            "wrong pattern activation input")?;
    }
    checks.witness(!timing.blocked && timing.rows.len() == 5, "incomplete pattern profiles")
}
