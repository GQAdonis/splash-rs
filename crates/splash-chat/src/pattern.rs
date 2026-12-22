//! Offline schema pattern searches. Create one budget per validation on its
//! blocking worker, including all branches and property names. The compiled
//! pattern is shareable. The clock and accumulator belong to the validation.

mod dfa;
mod meter;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, ThreadId};

use dfa::Dfa;
use meter::{Calibration, emit, measure, wall};
use nix::time::ClockId;
use serde::{Deserialize, Serialize};

const MAX_TIMEOUT_US: u64 = 50_000;
const MAX_CPU_US: u64 = 10_000_000;
const NS_PER_US: u64 = 1_000;

// Every block has a bounded number of table transitions even when matching
// adversarial Unicode input. State carries across UTF-8 and block boundaries.
const BLOCK_BYTES: usize = 2_048;

/// Operator-only ceilings. Both settings use integer microseconds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WireLimits")]
pub struct PatternLimits {
    match_timeout_us: u64,
    cpu_budget_us: u64,
}

#[derive(Deserialize)]
struct WireLimits {
    match_timeout_us: u64,
    cpu_budget_us: u64,
}

impl TryFrom<WireLimits> for PatternLimits {
    type Error = PatternError;

    fn try_from(value: WireLimits) -> Result<Self, PatternError> {
        Self::new(value.match_timeout_us, value.cpu_budget_us)
    }
}

impl PatternLimits {
    /// Reject zero or a ceiling above the corresponding server default.
    pub fn new(match_timeout_us: u64, cpu_budget_us: u64) -> Result<Self, PatternError> {
        if !(1..=MAX_TIMEOUT_US).contains(&match_timeout_us)
            || !(1..=MAX_CPU_US).contains(&cpu_budget_us)
        {
            return Err(PatternError::InvalidLimits);
        }
        Ok(Self { match_timeout_us, cpu_budget_us })
    }

    /// Monotonic time allowed for one search.
    #[must_use]
    pub fn match_timeout_us(self) -> u64 {
        self.match_timeout_us
    }

    /// Matching-thread CPU time shared by all searches in the validation.
    #[must_use]
    pub fn cpu_budget_us(self) -> u64 {
        self.cpu_budget_us
    }
}

impl Default for PatternLimits {
    fn default() -> Self {
        Self { match_timeout_us: MAX_TIMEOUT_US, cpu_budget_us: MAX_CPU_US }
    }
}

/// Failures are content-free, including when a compiler error quotes its input.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PatternError {
    /// An operator value is outside the allowed range.
    #[error("invalid schema pattern limits")]
    InvalidLimits,
    /// The schema uses syntax outside the supported search dialect.
    #[error("unsupported schema pattern")]
    Unsupported,
    /// The compiled expression outgrew its resource limit.
    #[error("schema pattern too complex")]
    Complexity,
    /// A compiled transition or accepting state could not be resolved.
    #[error("schema pattern state unavailable")]
    InvalidState,
    /// Clock, worker identity or checked timing arithmetic failed.
    #[error("schema pattern accounting unavailable")]
    Clock,
    /// One search reached its deadline.
    #[error("schema pattern search timed out")]
    Timeout,
    /// The host cancelled the validation independently of either pattern limit.
    #[error("schema pattern validation cancelled")]
    Cancelled,
    /// The running total exceeded the matching-thread CPU allowance.
    #[error("schema pattern CPU limit exceeded")]
    CpuBudget,
}

/// Immutable search automaton using LLGuidance's JSON Schema search syntax.
#[derive(Clone)]
pub struct Pattern(Arc<Dfa>);

impl Pattern {
    /// Compile before dispatch. Unsupported or excessive expressions fail closed.
    pub fn compile(source: &str) -> Result<Self, PatternError> {
        Dfa::compile(source).map(|dfa| Self(Arc::new(dfa)))
    }
}

/// The unit bracketed by the production CPU reads.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Block {
    /// A live, empty measurement outside the search, numbered from zero.
    Empty { sample: u8 },
    /// A contiguous range of input, with a one-based search ordinal.
    Search { ordinal: u64, offset: usize, bytes: usize },
}

/// Synchronous, content-free observations. All timestamps and charges are in ns.
/// The callback runs on the matching thread, outside the charged interval.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Event {
    /// A fresh validation starts with zero charged CPU.
    Open { limits: PatternLimits, total_ns: u64 },
    /// The live clock resolutions for this worker.
    Resolution { cpu_tick_ns: u64, wall_tick_ns: u64 },
    /// The monotonic timestamp immediately before the search.
    Started { ordinal: u64, wall_ns: u64 },
    /// Take an independent enclosing CPU sample here, immediately before return.
    Enter { block: Block, #[serde(with = "clock")] clock: ClockId },
    /// Take the other enclosing sample here, before processing the event.
    Leave { block: Block, #[serde(with = "clock")] clock: ClockId, before_ns: u64, after_ns: u64 },
    /// Successful transitions left a live cursor with work still pending.
    /// Correlate with the enclosing block samples on both sides of the deadline.
    Advanced { ordinal: u64, consumed: usize, remaining: usize },
    /// A deadline check stopped the walk with live, unconsumed input.
    CancelRequested { ordinal: u64, consumed: usize, wall_ns: u64 },
    /// The walk returned by its cancellation path. Its cursor no longer exists.
    Interrupted { ordinal: u64, consumed: usize, wall_ns: u64 },
    /// The host stopped a dispatched walk before a block could start.
    HostCancelled { ordinal: u64, consumed: usize, wall_ns: u64 },
    /// The actual charge and decision. A normal but late return reports a timeout
    /// here without claiming an active interruption.
    Charged {
        ordinal: u64,
        wall_ns: u64,
        raw_ns: u64,
        overhead_ns: u64,
        charge_ns: u64,
        total_ns: u64,
        outcome: Result<(), PatternError>,
    },
    /// The budget was dropped. The host reports worker and permit release separately.
    Closed { searches: u64, total_ns: u64, failure: Option<PatternError> },
}

// Preserve the actual syscall argument across the private worker pipe.
mod clock {
    use nix::libc::clockid_t;
    use nix::time::ClockId;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(id: &ClockId, serializer: S) -> Result<S::Ok, S::Error> {
        id.as_raw().serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ClockId, D::Error> {
        clockid_t::deserialize(deserializer).map(ClockId::from_raw)
    }
}

/// Bind one observer to the request and validation IDs. Callbacks must be
/// nonblocking and must not reenter the validator. Independent timing needs
/// the raw empty and work brackets, observer cost and clock uncertainty.
pub trait Observer: Send + Sync {
    /// Compare the borrowed input in memory before dispatch. Never record it.
    fn dispatch(&self, _ordinal: u64, _input: &str) {}

    /// Worker only. Observe live searches with separate clocks.
    fn observe(&self, _event: Event) {}

    /// Host only. Receive the bounded, content-free matching thread record.
    /// No events are replayed on the host thread as live measurements.
    fn measured(&self, _report: &crate::validation::PatternReport) {}
}

/// A terminal failure sticks, even when a schema combinator tries another branch.
pub struct Budget {
    limits: PatternLimits,
    observer: Option<Arc<dyn Observer>>,
    cancelled: Option<Arc<AtomicBool>>,
    worker: Option<(ThreadId, Calibration)>,
    searches: u64,
    total_ns: u64,
    failure: Option<PatternError>,
}

impl Budget {
    /// Begin with fresh accounting. No clocks are consulted for pattern-free schemas.
    #[must_use]
    pub fn new(limits: PatternLimits) -> Self {
        Self {
            limits,
            observer: None,
            cancelled: None,
            worker: None,
            searches: 0,
            total_ns: 0,
            failure: None,
        }
    }

    /// Attach a request-scoped observer without changing the matcher or its limits.
    #[must_use]
    pub fn observed(limits: PatternLimits, observer: Arc<dyn Observer>) -> Self {
        let mut budget = Self::new(limits);
        observer.observe(Event::Open { limits, total_ns: budget.total_ns });
        budget.observer = Some(observer);
        budget
    }

    /// Cooperate with a one-way host cancellation flag on the blocking worker.
    /// A host stop cannot stand in for an observed pattern deadline.
    #[must_use]
    pub fn with_cancellation(mut self, cancelled: Arc<AtomicBool>) -> Self {
        self.cancelled = Some(cancelled);
        self
    }

    /// Consult after the entire schema traversal, including a successful verdict.
    #[must_use]
    pub fn failure(&self) -> Option<PatternError> {
        self.failure.or_else(|| {
            host_cancelled(self.cancelled.as_deref()).then_some(PatternError::Cancelled)
        })
    }

    /// Search once, charging before another search or a verdict can be returned.
    /// Any error invalidates the whole validation.
    pub fn search(&mut self, pattern: &Pattern, input: &str) -> Result<bool, PatternError> {
        if let Some(error) = self.failure() {
            self.failure = Some(error);
            return Err(error);
        }
        let result = self.run(&pattern.0, input);
        self.failure = result.as_ref().err().copied();
        result
    }

    fn run(&mut self, dfa: &Dfa, input: &str) -> Result<bool, PatternError> {
        let observer = self.observer.as_deref();
        let id = thread::current().id();
        let calibration = match self.worker {
            Some((worker, calibration)) if worker == id => calibration,
            Some(_) => return Err(PatternError::Clock),
            None => {
                let calibration = Calibration::read(observer)?;
                self.worker = Some((id, calibration));
                calibration
            }
        };
        let cancelled = self.cancelled.as_deref();
        if host_cancelled(cancelled) {
            return Err(PatternError::Cancelled);
        }
        let ordinal = self.searches.checked_add(1).ok_or(PatternError::Clock)?;
        self.searches = ordinal;
        if let Some(observer) = observer {
            observer.dispatch(ordinal, input);
        }
        let timeout_ns = self.limits.match_timeout_us * NS_PER_US;
        let mut search = Search {
            observer,
            cancelled,
            ordinal,
            timeout_ns,
            calibration,
            raw_ns: 0,
            overhead_ns: 0,
            started_ns: wall()?,
        };
        emit(observer, Event::Started { ordinal, wall_ns: search.started_ns });
        let result = search.walk(dfa, input.as_bytes())?;
        let wall_ns = wall()?;
        match result {
            Exit::Interrupted(consumed) => {
                emit(observer, Event::Interrupted { ordinal, consumed, wall_ns });
            }
            Exit::HostCancelled(consumed) => {
                emit(observer, Event::HostCancelled { ordinal, consumed, wall_ns });
            }
            Exit::Finished(_) => {}
        }

        // Short intervals can be below the measured clock cost. Retain both
        // raw quantities, so zero charges remain explicitly observable.
        let charge_ns = search.raw_ns.saturating_sub(search.overhead_ns);
        self.total_ns = self.total_ns.checked_add(charge_ns).ok_or(PatternError::Clock)?;
        let elapsed = wall_ns.checked_sub(search.started_ns).ok_or(PatternError::Clock)?;
        let decision = match result {
            Exit::Interrupted(_) => Err(PatternError::Timeout),
            Exit::HostCancelled(_) => Err(PatternError::Cancelled),
            Exit::Finished(_) if elapsed >= timeout_ns => Err(PatternError::Timeout),
            Exit::Finished(_) if self.total_ns > self.limits.cpu_budget_us * NS_PER_US => {
                Err(PatternError::CpuBudget)
            }
            Exit::Finished(_) if host_cancelled(cancelled) => Err(PatternError::Cancelled),
            Exit::Finished(matched) => Ok(matched),
        };
        emit(observer, Event::Charged {
            ordinal,
            wall_ns,
            raw_ns: search.raw_ns,
            overhead_ns: search.overhead_ns,
            charge_ns,
            total_ns: self.total_ns,
            outcome: decision.map(|_| ()),
        });
        decision
    }
}

impl Drop for Budget {
    fn drop(&mut self) {
        emit(self.observer.as_deref(), Event::Closed {
            searches: self.searches,
            total_ns: self.total_ns,
            failure: self.failure(),
        });
    }
}

enum Exit {
    Finished(bool),
    Interrupted(usize),
    HostCancelled(usize),
}

fn host_cancelled(flag: Option<&AtomicBool>) -> bool {
    flag.is_some_and(|flag| flag.load(Ordering::Acquire))
}

struct Search<'a> {
    observer: Option<&'a dyn Observer>,
    cancelled: Option<&'a AtomicBool>,
    ordinal: u64,
    timeout_ns: u64,
    calibration: Calibration,
    raw_ns: u64,
    overhead_ns: u64,
    started_ns: u64,
}

impl Search<'_> {
    fn walk(&mut self, dfa: &Dfa, mut remaining: &[u8]) -> Result<Exit, PatternError> {
        let mut state = dfa.initial;
        let mut offset = 0;
        loop {
            if host_cancelled(self.cancelled) {
                return Ok(Exit::HostCancelled(offset));
            }
            let (bytes, rest) = remaining.split_at(remaining.len().min(BLOCK_BYTES));
            let block = Block::Search { ordinal: self.ordinal, offset, bytes: bytes.len() };
            let (step, ns) = measure(self.observer, block, || {
                let next = dfa.advance(state, bytes)?;
                let verdict = if next == 0 || rest.is_empty() {
                    Some(dfa.accepts(next)?)
                } else {
                    None
                };
                Ok::<_, PatternError>((next, verdict))
            })?;
            self.raw_ns = self.raw_ns.checked_add(ns).ok_or(PatternError::Clock)?;
            self.overhead_ns = self.overhead_ns.checked_add(self.calibration.overhead_ns)
                .ok_or(PatternError::Clock)?;
            let (next, verdict) = step?;
            if let Some(matched) = verdict {
                return Ok(Exit::Finished(matched));
            }
            state = next;
            offset += bytes.len();
            remaining = rest;
            emit(self.observer, Event::Advanced {
                ordinal: self.ordinal,
                consumed: offset,
                remaining: remaining.len(),
            });

            // Request cancellation as soon as the lower elapsed bound reaches
            // the deadline. The outer veto uses the unadjusted logical deadline
            // even if the search finishes within the clock uncertainty window.
            let now = wall()?;
            let elapsed = now.checked_sub(self.started_ns).ok_or(PatternError::Clock)?;
            if elapsed.saturating_sub(self.calibration.guard_ns) >= self.timeout_ns {
                emit(self.observer, Event::CancelRequested {
                    ordinal: self.ordinal,
                    consumed: offset,
                    wall_ns: now,
                });
                return Ok(Exit::Interrupted(offset));
            }
        }
    }
}
