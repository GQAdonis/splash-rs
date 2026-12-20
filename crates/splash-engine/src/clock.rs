//! The retry hint given to callers while the engine recovers.
//!
//! A port of `_recovery_retry_after_locked` in upstream's `server/backend.py`.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use crate::budgets::{RETRY_AFTER_LIMIT_SECONDS, START_RETRY_WINDOW};

/// The handle and supervisor consult the same timing data while recovering.
#[derive(Clone)]
pub(crate) struct RecoveryClock {
    timing: Arc<Mutex<Timing>>,
    ready_timeout: Duration,
}

#[derive(Default)]
struct Timing {
    /// When the next spawn is due, while it waits for its backoff.
    due: Option<Instant>,
    /// When the engine being started was spawned.
    spawned_at: Option<Instant>,
    /// How long the last successful start took from spawn to Ready.
    last_start: Duration,
}

impl RecoveryClock {
    pub(crate) fn new(ready_timeout: Duration) -> Self {
        Self {
            timing: Arc::default(),
            ready_timeout,
        }
    }

    /// The clock holds plain data. No guard crosses an await or publication.
    fn timing(&self) -> MutexGuard<'_, Timing> {
        self.timing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A relaunch is owed at `due` and nothing is spawned yet.
    pub(crate) fn relaunch_due(&self, due: Instant) {
        let mut timing = self.timing();
        timing.due = Some(due);
        timing.spawned_at = None;
    }

    /// The relaunched engine was spawned.
    pub(crate) fn spawned(&self, at: Instant) {
        self.timing().spawned_at = Some(at);
    }

    /// The relaunched engine is Ready after `took`.
    pub(crate) fn ready(&self, took: Duration) {
        *self.timing() = Timing {
            last_start: took,
            ..Timing::default()
        };
    }

    /// Seconds until the next bound on the relaunched engine's start still
    /// ahead, from 1 to 59.
    ///
    /// The engine should be Ready as long after its spawn as the last start
    /// took; past that it may wait for memory, up to the start retry window
    /// more; past that the ready timeout ends it. Before the spawn the wait is
    /// the rest of the backoff plus the last start's duration.
    pub(crate) fn retry_after_seconds(&self) -> u32 {
        let timing = self.timing();
        let now = Instant::now();
        let wait = match timing.spawned_at {
            None => {
                let backoff = timing
                    .due
                    .map_or(Duration::ZERO, |due| due.saturating_duration_since(now));
                backoff.saturating_add(timing.last_start)
            }
            Some(spawned_at) => {
                let since = now.saturating_duration_since(spawned_at);
                let bounds = [
                    timing.last_start,
                    timing.last_start.saturating_add(START_RETRY_WINDOW),
                    self.ready_timeout,
                ];
                bounds
                    .into_iter()
                    .filter_map(|bound| bound.checked_sub(since))
                    .find(|left| !left.is_zero())
                    .unwrap_or(Duration::ZERO)
            }
        };
        let whole_seconds = wait.as_secs().saturating_add(u64::from(wait.subsec_nanos() > 0));
        u32::try_from(whole_seconds)
            .unwrap_or(u32::MAX)
            .clamp(1, RETRY_AFTER_LIMIT_SECONDS)
    }
}
