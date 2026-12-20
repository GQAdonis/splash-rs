//! When to relaunch a failed engine.
//!
//! A port of `RestartPolicy` in upstream's `server/supervision.py`.

use std::time::Duration;

use splash_protocol::StartFailureKind;

use crate::budgets::{
    BACKOFF_BASE, BACKOFF_CAP, BACKOFF_DOUBLINGS, CRASH_LOOP_FAILURES, PROBATION,
};

/// Whether every relaunch would meet a start failure of this kind again: a
/// setting the engine refuses, a Mac that cannot run it, model files it cannot
/// serve, and a start another process's GPU memory starved.
pub(crate) const fn is_permanent(kind: StartFailureKind) -> bool {
    matches!(
        kind,
        StartFailureKind::Configuration
            | StartFailureKind::Device
            | StartFailureKind::Model
            | StartFailureKind::CommandMemory
    )
}

/// Whether a start failed for want of memory the host, Metal or the budget
/// refused. Such a failure says nothing about the engine.
const fn is_memory(kind: StartFailureKind) -> bool {
    matches!(
        kind,
        StartFailureKind::HostMemory
            | StartFailureKind::DriverAllocation
            | StartFailureKind::MemoryBudget
            | StartFailureKind::ContextBudget
    )
}

/// One engine failure, as the policy sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Failure {
    /// How long the engine served after Ready; zero for a start that failed.
    pub(crate) served: Duration,
    /// The kind of the engine's StartFailed, for a start it refused.
    pub(crate) start_kind: Option<StartFailureKind>,
    /// The engine's executable could not be started at all.
    pub(crate) spawn_failed: bool,
}

/// Relaunch at once after the first failure of a streak, then after a backoff
/// that doubles with each failure in a row, up to the cap. Never after a
/// permanent failure, nor at the sixth short-lived failure in a row. A start
/// that failed for want of memory backs off as any other but neither adds to
/// the short-lived failures nor clears them.
#[derive(Debug, Default)]
pub(crate) struct RestartPolicy {
    /// Failures in a row since a full probation of service.
    streak: u32,
    /// Of those, the short-lived ones a start's want of memory did not cause.
    short_lived_failures: u32,
}

impl RestartPolicy {
    /// How long to wait before the relaunch `failure` owes; `None` for none.
    pub(crate) fn after(&mut self, failure: Failure) -> Option<Duration> {
        if failure.spawn_failed || failure.start_kind.is_some_and(is_permanent) {
            return None;
        }
        let for_want_of_memory = failure.start_kind.is_some_and(is_memory);
        if failure.served >= PROBATION {
            self.streak = 0;
            self.short_lived_failures = 0;
        } else if !for_want_of_memory {
            self.short_lived_failures += 1;
            if self.short_lived_failures == CRASH_LOOP_FAILURES {
                return None;
            }
        }
        self.streak = self.streak.saturating_add(1);
        if self.streak == 1 {
            return Some(Duration::ZERO);
        }
        let doublings = (self.streak - 2).min(BACKOFF_DOUBLINGS);
        Some((BACKOFF_BASE * 2u32.pow(doublings)).min(BACKOFF_CAP))
    }
}
