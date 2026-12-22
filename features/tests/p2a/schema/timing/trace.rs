//! Reduce one ordered, request-scoped stream. A normal return never becomes
//! an interruption by virtue of the Charged outcome or HTTP status.
use nix::time::ClockId;
use serde::{Deserialize, Serialize};
use splash_core::{
    PatternBlock, PatternError, PatternEvent as E, PatternPoint as Point, PatternReport,
    PatternSample as Sample,
};

use super::{Fault, MISSING, Result};

const WRONG: Fault = Fault::Fail("inconsistent matcher event sequence");
pub(super) const THREAD_CPU: u8 = 1;
pub(super) const MONOTONIC: u8 = 2;

#[derive(Clone, Copy, Default, Deserialize, Serialize)]
pub(super) struct Bounds {
    pub lo: u64,
    pub hi: u64,
}

impl Bounds {
    pub fn add(self, other: Self) -> Result<Self> {
        Ok(Self {
            lo: self.lo.checked_add(other.lo).ok_or(MISSING)?,
            hi: self.hi.checked_add(other.hi).ok_or(MISSING)?,
        })
    }

    pub fn contains(self, n: u64) -> bool {
        self.lo <= n && n <= self.hi
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct Trace {
    pub limits: [u64; 2],
    pub cpu_tick: u64,
    pub wall_tick: u64,
    pub clock: u8,
    pub empty: Vec<Pair>,
    pub searches: Vec<Search>,
    pub end: u8,
    pub total: u64,
}

#[derive(Default, Deserialize, Serialize)]
pub(super) struct Search {
    pub expected: bool,
    pub bytes: usize,
    pub blocks: Vec<Pair>,
    pub request: Option<Bounds>,
    pub interruption: Option<Bounds>,
    pub interrupt_gap: Option<Bounds>,
    pub active: Option<Vec<Progress>>,
    pub elapsed: Bounds,
    pub charge: u64,
    pub total: u64,
    pub outcome: u8,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Progress {
    pub consumed: usize,
    pub remaining: usize,
    pub after_ns: u64,
    pub before_ns: u64,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Pair {
    pub inner: u64,
    pub outer: u64,
    pub bytes: usize,
}

fn outcome(error: Option<PatternError>) -> u8 {
    match error {
        None => 0,
        Some(PatternError::Timeout) => 1,
        Some(PatternError::CpuBudget) => 2,
        Some(_) => 3,
    }
}

type BlockKey = (u64, usize, usize);

fn key(block: PatternBlock) -> BlockKey {
    match block {
        PatternBlock::Empty { sample } => (0, usize::from(sample), 0),
        PatternBlock::Search { ordinal, offset, bytes } => (ordinal, offset, bytes),
    }
}

// Absolute production timestamps must lie inside separate callback brackets.
// The full bracket width is retained in addition to two resolution ticks.
fn bracket(samples: &[Sample], i: usize, stamp: u64) -> Result<Bounds> {
    let lo = samples.get(i.checked_sub(1).ok_or(MISSING)?).ok_or(MISSING)?.wall_out_ns;
    let hi = samples.get(i).ok_or(MISSING)?.wall_in_ns;
    let interval = Bounds { lo, hi };
    if !interval.contains(stamp) {
        return Err(WRONG);
    }
    Ok(interval)
}

fn elapsed(start: Bounds, end: Bounds, guard: u64) -> Bounds {
    Bounds {
        lo: end.lo.saturating_sub(start.hi).saturating_sub(guard),
        hi: end.hi.saturating_sub(start.lo).saturating_add(guard),
    }
}

fn next(samples: &[Sample], index: &mut usize) -> Result<Sample> {
    let sample = *samples.get(*index).ok_or(MISSING)?;
    *index += 1;
    Ok(sample)
}

fn pair(
    samples: &[Sample], index: &mut usize, source: &mut u8,
) -> Result<(Pair, BlockKey)> {
    let enter = next(samples, index)?;
    let leave = next(samples, index)?;
    let Point::Event(E::Enter { block, clock }) = enter.point else { return Err(MISSING) };
    let Point::Event(E::Leave { block: end, clock: read, before_ns, after_ns }) = leave.point
        else { return Err(MISSING) };
    if clock != ClockId::CLOCK_THREAD_CPUTIME_ID || read != clock {
        *source = if clock == ClockId::CLOCK_MONOTONIC && read == clock { MONOTONIC } else { 0 };
    }
    let left = enter.cpu_ns.ok_or(MISSING)?;
    let right = leave.cpu_ns.ok_or(MISSING)?;
    if key(block) != key(end) || (*source == THREAD_CPU && (left > before_ns || after_ns > right)) {
        return Err(WRONG);
    }
    Ok((Pair {
        inner: after_ns.checked_sub(before_ns).ok_or(WRONG)?,
        outer: right.checked_sub(left).ok_or(MISSING)?,
        bytes: key(block).2,
    }, key(block)))
}

pub(super) fn read(trace: &PatternReport) -> Result<Trace> {
    let samples = trace.samples.as_slice();
    let mut index = 0;
    let opened = next(samples, &mut index)?;
    let Point::Event(E::Open { limits, total_ns }) = opened.point else { return Err(MISSING) };
    if total_ns != 0 {
        return Err(Fault::Fail("stale matching CPU total"));
    }
    let Point::Event(E::Resolution { cpu_tick_ns, wall_tick_ns }) = next(samples, &mut index)?.point
        else { return Err(MISSING) };
    if trace.cpu_tick_ns != Some(cpu_tick_ns) || trace.wall_tick_ns != Some(wall_tick_ns) {
        return Err(MISSING);
    }
    let guard = wall_tick_ns.checked_mul(2).ok_or(MISSING)?;
    let mut result = Trace {
        limits: [limits.match_timeout_us(), limits.cpu_budget_us()],
        cpu_tick: cpu_tick_ns, wall_tick: wall_tick_ns, clock: THREAD_CPU, empty: Vec::new(),
        searches: Vec::new(), end: 0, total: 0,
    };
    let mut means = Vec::new();
    for group in 0..5 {
        let mut sum = 0_u64;
        for n in 0..16 {
            let (blank, id) = pair(samples, &mut index, &mut result.clock)?;
            if id != (0, group * 16 + n, 0) {
                return Err(WRONG);
            }
            sum = sum.checked_add(blank.inner).ok_or(MISSING)?;
            result.empty.push(blank);
        }
        means.push(sum.checked_add(8).ok_or(MISSING)? / 16);
    }
    means.sort_unstable();
    let overhead = *means.get(2).ok_or(MISSING)?;
    loop {
        let sample = next(samples, &mut index)?;
        match sample.point {
            Point::Dispatch { ordinal, bytes, matches_answer } => {
                if ordinal != result.searches.len() as u64 + 1 || result.end != 0 {
                    return Err(Fault::Fail("search after budget decision"));
                }
                // The worker compares the borrowed dispatch to that exact
                // ordinal in its input. The host separately checks the entire
                // decoded input against both engine commits and the fixture.
                let mut search = Search { bytes, expected: matches_answer, ..Search::default() };
                read_search(samples, &mut index, &mut result.clock, &mut search,
                    ordinal, guard, overhead)?;
                result.end = search.outcome;
                result.total = result.total.checked_add(search.charge).ok_or(WRONG)?;
                if result.total != search.total {
                    return Err(Fault::Fail("wrong cumulative sum"));
                }
                result.searches.push(search);
            }
            Point::Event(E::Closed { searches, total_ns, failure }) => {
                if index != samples.len() || searches != result.searches.len() as u64
                    || total_ns != result.total || outcome(failure) != result.end
                {
                    return Err(WRONG);
                }
                return Ok(result);
            }
            _ => return Err(MISSING),
        }
    }
}

fn read_search(
    samples: &[Sample], index: &mut usize, source: &mut u8, search: &mut Search,
    ordinal: u64, guard: u64, overhead: u64,
) -> Result<()> {
    let Point::Event(E::Started { ordinal: id, wall_ns }) = next(samples, index)?.point
        else { return Err(MISSING) };
    if id != ordinal {
        return Err(WRONG);
    }
    let start = bracket(samples, *index - 1, wall_ns)?;
    let mut offset = 0;
    let mut raw = 0_u64;
    let mut progress = Vec::new();
    let mut interrupted_at = None;
    loop {
        let begin = samples.get(*index).ok_or(MISSING)?.wall_out_ns;
        let (block, (id, at, bytes)) = pair(samples, index, source)?;
        let end = samples.get(*index - 1).ok_or(MISSING)?.wall_in_ns;
        if id != ordinal || at != offset || bytes == 0 || bytes > search.bytes.saturating_sub(offset) {
            return Err(WRONG);
        }
        raw = raw.checked_add(block.inner).ok_or(MISSING)?;
        offset += bytes;
        search.blocks.push(block);
        if offset == search.bytes {
            break;
        }
        let Point::Event(E::Advanced { ordinal: id, consumed, remaining }) = next(samples, index)?.point
            else { return Err(MISSING) };
        if id != ordinal || consumed != offset || remaining != search.bytes - offset {
            return Err(WRONG);
        }
        let span = elapsed(start, Bounds { lo: begin, hi: end }, guard);
        progress.push(Progress {
            consumed, remaining, after_ns: span.lo, before_ns: span.hi,
        });
        if let Point::Event(E::CancelRequested { ordinal: id, consumed, wall_ns }) =
            samples.get(*index).ok_or(MISSING)?.point
        {
            if id != ordinal || consumed != offset {
                return Err(WRONG);
            }
            let requested = bracket(samples, *index, wall_ns)?;
            search.request = Some(elapsed(start, requested, guard));
            *index += 1;
            let Point::Event(E::Interrupted { ordinal: id, consumed, wall_ns: stopped }) =
                next(samples, index)?.point else { return Err(WRONG) };
            if id != ordinal || consumed != offset || stopped < wall_ns {
                return Err(WRONG);
            }
            let interrupted = bracket(samples, *index - 1, stopped)?;
            search.interruption = Some(elapsed(start, interrupted, guard));
            search.interrupt_gap = Some(elapsed(requested, interrupted, guard));
            interrupted_at = Some(stopped);
            break;
        }
    }
    search.active = Some(progress);
    let Point::Event(E::Charged {
        ordinal: id, raw_ns, overhead_ns, wall_ns, charge_ns, total_ns, outcome: decision,
    }) = next(samples, index)?.point else { return Err(MISSING) };
    if interrupted_at.is_some_and(|stopped| stopped != wall_ns) {
        return Err(WRONG);
    }
    if id != ordinal || raw != raw_ns || overhead.checked_mul(search.blocks.len() as u64) != Some(overhead_ns)
        || charge_ns != raw.saturating_sub(overhead_ns)
    {
        return Err(Fault::Fail("wrong matching CPU charge"));
    }
    search.elapsed = match search.interruption {
        Some(interval) => interval,
        None => elapsed(start, bracket(samples, *index - 1, wall_ns)?, guard),
    };
    search.charge = charge_ns;
    search.total = total_ns;
    search.outcome = outcome(decision.err());
    Ok(())
}
