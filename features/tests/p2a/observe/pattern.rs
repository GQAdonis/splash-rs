//! SCHEMA-1 independent measurements on the actual matching thread. Keep
//! raw observations, including all empty brackets, for the case comparator.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, ThreadId};
use std::time::Instant;

use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use splash_core::{PatternEvent, PatternObserver};

use super::{Fault, Result};

/// Host-only callbacks. Install the independent watchdog before dispatch.
/// These callbacks may signal it but must never wait for it. Compare the
/// search string in place against the ordered fixture and keep only a flag.
pub trait PatternWitness: Send + Sync {
    fn opened(&self, request_id: &str, validation_id: usize);
    fn matches(&self, request_id: &str, validation_id: usize, ordinal: u64, input: &str) -> bool;
    fn closed(&self, request_id: &str, validation_id: usize);
}

#[derive(Clone, Copy)]
pub enum PatternPoint {
    Dispatch { ordinal: u64, bytes: usize, expected: bool },
    Event(PatternEvent),
}

#[derive(Clone, Copy)]
pub struct PatternSample {
    pub point: PatternPoint,
    pub thread: ThreadId,
    pub wall_in_ns: u64,
    pub wall_out_ns: u64,
    /// Taken last on Enter and first on Leave. The difference encloses the
    /// production sample pair. It includes clock costs and is not a charge.
    pub cpu_ns: Option<u64>,
}

// One whole validation, including the 80 calibration pairs, the 32 possible
// blocks of B, and the 12 possible blocks of C. Never grow on the timed path.
const SAMPLE_LIMIT: usize = 1024;
const CPU: ClockId = ClockId::CLOCK_THREAD_CPUTIME_ID;
const WALL: ClockId = ClockId::CLOCK_MONOTONIC;

fn now(clock: ClockId) -> Option<u64> {
    u64::try_from(clock.now().ok()?.num_nanoseconds()).ok()
}

fn tick(clock: ClockId) -> Option<u64> {
    u64::try_from(clock.res().ok()?.num_nanoseconds()).ok().filter(|tick| *tick > 0)
}

pub struct PatternTrace {
    pub request_id: Arc<str>,
    pub validation_id: usize,
    pub opened_at: Instant,
    closed_at: OnceLock<Instant>,
    pub wall_tick_ns: Option<u64>,
    pub cpu_tick_ns: Option<u64>,
    witness: Arc<dyn PatternWitness>,
    next: AtomicUsize,
    samples: Box<[OnceLock<PatternSample>]>,
}

impl PatternTrace {
    pub(super) fn new(
        request_id: Arc<str>,
        validation_id: usize,
        witness: Arc<dyn PatternWitness>,
    ) -> Arc<Self> {
        let opened_at = Instant::now();
        witness.opened(&request_id, validation_id);
        Arc::new(Self {
            request_id,
            validation_id,
            opened_at,
            closed_at: OnceLock::new(),
            wall_tick_ns: tick(WALL),
            cpu_tick_ns: tick(CPU),
            witness,
            next: AtomicUsize::new(0),
            samples: (0..SAMPLE_LIMIT).map(|_| OnceLock::new()).collect(),
        })
    }

    pub fn closed_at(&self) -> Option<Instant> {
        self.closed_at.get().copied()
    }

    /// Use after Closed. Missing clocks or interrupted acquisition must not
    /// produce an apparently shorter series of successful searches.
    pub fn samples(&self) -> Result<Vec<PatternSample>> {
        if self.closed_at.get().is_none() || self.wall_tick_ns.is_none() || self.cpu_tick_ns.is_none() {
            return Err(Fault::Blocked("validation or clock evidence incomplete"));
        }
        let count = self.next.load(Ordering::Acquire);
        let slots = self.samples.get(..count).ok_or(Fault::Blocked("pattern trace exhausted"))?;
        slots.iter().map(|slot| {
            let sample = slot.get().copied().ok_or(Fault::Blocked("pattern clock sample missing"))?;
            if matches!(sample.point, PatternPoint::Event(
                PatternEvent::Enter { .. } | PatternEvent::Leave { .. }
            )) && sample.cpu_ns.is_none() {
                return Err(Fault::Blocked("matching thread clock unavailable"));
            }
            Ok(sample)
        }).collect()
    }

    fn record(&self, point: PatternPoint, wall_in: Option<u64>, cpu_in: Option<u64>) {
        let index = self.next.fetch_add(1, Ordering::Relaxed);
        let Some(slot) = self.samples.get(index) else {
            return;
        };
        let thread = thread::current().id();
        let (Some(wall_in_ns), Some(wall_out_ns)) = (wall_in, now(WALL)) else {
            return;
        };
        let cpu_ns = match point {
            PatternPoint::Event(PatternEvent::Enter { .. }) => now(CPU),
            PatternPoint::Event(PatternEvent::Leave { .. }) => cpu_in,
            _ => None,
        };
        let _ = slot.set(PatternSample { point, thread, wall_in_ns, wall_out_ns, cpu_ns });
    }
}

impl PatternObserver for PatternTrace {
    fn dispatch(&self, ordinal: u64, input: &str) {
        let wall_in = now(WALL);
        let expected = self.witness.matches(&self.request_id, self.validation_id, ordinal, input);
        self.record(PatternPoint::Dispatch { ordinal, bytes: input.len(), expected }, wall_in, None);
    }

    fn observe(&self, event: PatternEvent) {
        let cpu_in = if matches!(event, PatternEvent::Leave { .. }) { now(CPU) } else { None };
        let wall_in = now(WALL);
        self.record(PatternPoint::Event(event), wall_in, cpu_in);
        if matches!(event, PatternEvent::Closed { .. }) {
            let _ = self.closed_at.set(Instant::now());
            self.witness.closed(&self.request_id, self.validation_id);
        }
    }
}
