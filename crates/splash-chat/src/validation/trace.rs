//! Independent measurements in the disposable process. No IPC, allocation,
//! formatting or host calls between search start and the charge decision.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::pattern::{Event, Observer};

// Includes all 80 empty pairs and the blocks of the longest reviewed profile.
const CAPACITY: usize = 1024;
const CPU: ClockId = ClockId::CLOCK_THREAD_CPUTIME_ID;
const WALL: ClockId = ClockId::CLOCK_MONOTONIC;

// A per-process thread ordinal. Never substitute the host callback's thread
// identity for the thread on which a clock reading was taken.
static NEXT_THREAD: AtomicU64 = AtomicU64::new(1);
thread_local! {
    static THREAD: u64 = NEXT_THREAD.fetch_add(1, Ordering::Relaxed);
}

/// One event on the matching thread, including comparison before dispatch.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum PatternPoint {
    /// The search input equals the decoded answer string or the same ordinal
    /// array item. The host must separately establish the expected answer.
    Dispatch { ordinal: u64, bytes: usize, matches_answer: bool },
    /// A live matcher event, including the clock actually used for each block.
    Event(Event),
}

/// Endpoints of an independent callback bracket in nanoseconds.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct PatternSample {
    /// The associated dispatch, production measurement or decision.
    pub point: PatternPoint,
    /// Unique within this worker process.
    pub thread: u64,
    /// Monotonic sample on entry.
    pub wall_in_ns: u64,
    /// Monotonic sample on exit.
    pub wall_out_ns: u64,
    /// Read last on Enter and first on Leave, enclosing the production pair.
    pub cpu_ns: Option<u64>,
}

/// One private pipe, one worker, one validation. Missing observations invalidate
/// attribution. The report never includes inputs or their digests.
#[derive(Clone, Serialize, Deserialize)]
pub struct PatternReport {
    /// Kernel PID, also observed independently by the spawning supervisor.
    pub pid: u32,
    /// Independent matching thread clock resolution.
    pub cpu_tick_ns: Option<u64>,
    /// Independent monotonic clock resolution.
    pub wall_tick_ns: Option<u64>,
    /// Number of missing observations, including overflow or failed clocks.
    pub lost: usize,
    /// Ordered worker observations with no reconstructed entries.
    pub samples: Vec<PatternSample>,
}

fn read(clock: ClockId) -> Option<u64> {
    u64::try_from(clock.now().ok()?.num_nanoseconds()).ok()
}

fn tick(clock: ClockId) -> Option<u64> {
    u64::try_from(clock.res().ok()?.num_nanoseconds()).ok().filter(|n| *n != 0)
}

pub(super) fn monotonic() -> std::io::Result<u64> {
    read(WALL).ok_or_else(|| std::io::Error::from(std::io::ErrorKind::Unsupported))
}

pub(super) struct Trace {
    answer: Option<Value>,
    cpu_tick_ns: Option<u64>,
    wall_tick_ns: Option<u64>,
    next: AtomicUsize,
    entries: Box<[OnceLock<PatternSample>]>,
}

impl Trace {
    pub(super) fn new(answer: &str) -> Self {
        Self {
            answer: serde_json::from_str(answer).ok(),
            cpu_tick_ns: tick(CPU),
            wall_tick_ns: tick(WALL),
            next: AtomicUsize::new(0),
            entries: (0..CAPACITY).map(|_| OnceLock::new()).collect(),
        }
    }

    pub(super) fn report(&self) -> PatternReport {
        let samples: Vec<_> = self.entries.iter().filter_map(|slot| slot.get().copied()).collect();
        PatternReport {
            pid: std::process::id(),
            cpu_tick_ns: self.cpu_tick_ns,
            wall_tick_ns: self.wall_tick_ns,
            lost: self.next.load(Ordering::Acquire).saturating_sub(samples.len()),
            samples,
        }
    }

    fn record(&self, point: PatternPoint, start: Option<u64>, cpu: Option<u64>) {
        let index = self.next.fetch_add(1, Ordering::Relaxed);
        let Some(slot) = self.entries.get(index) else { return };
        let thread = THREAD.with(|id| *id);
        let (Some(wall_in_ns), Some(wall_out_ns)) = (start, read(WALL)) else { return };
        let cpu_ns = match point {
            PatternPoint::Event(Event::Enter { .. }) => read(CPU),
            PatternPoint::Event(Event::Leave { .. }) => cpu,
            _ => None,
        };
        if cpu_ns.is_none()
            && matches!(point, PatternPoint::Event(Event::Enter { .. } | Event::Leave { .. }))
        {
            return;
        }
        let _ = slot.set(PatternSample { point, thread, wall_in_ns, wall_out_ns, cpu_ns });
    }
}

impl Observer for Trace {
    fn dispatch(&self, ordinal: u64, input: &str) {
        let start = read(WALL);
        let candidate = match self.answer.as_ref() {
            Some(Value::Array(items)) => usize::try_from(ordinal)
                .ok().and_then(|n| n.checked_sub(1)).and_then(|i| items.get(i)),
            value if ordinal == 1 => value,
            _ => None,
        };
        let matches_answer = candidate.and_then(Value::as_str) == Some(input);
        self.record(PatternPoint::Dispatch { ordinal, bytes: input.len(), matches_answer }, start, None);
    }

    fn observe(&self, event: Event) {
        let cpu = if matches!(event, Event::Leave { .. }) { read(CPU) } else { None };
        self.record(PatternPoint::Event(event), read(WALL), cpu);
    }
}
