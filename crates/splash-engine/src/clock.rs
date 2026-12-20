//! The retry hint given to callers while the engine recovers.
//!
//! A port of `_recovery_retry_after_locked` in upstream's `server/backend.py`.

use std::time::Duration;

use tokio::time::Instant;

use crate::budgets::{RETRY_AFTER_LIMIT_SECONDS, START_RETRY_WINDOW};

/// What is known about the relaunch under way.
#[derive(Debug, Default)]
pub(crate) struct RecoveryClock {
    /// When the next spawn is due, while it waits for its backoff.
    due: Option<Instant>,
    /// When the engine being started was spawned.
    spawned_at: Option<Instant>,
    /// How long the last successful start took from spawn to Ready.
    last_start: Duration,
}

impl RecoveryClock {
    /// A clock for an engine whose first start took `last_start`.
    pub(crate) fn new(last_start: Duration) -> Self {
        Self {
            due: None,
            spawned_at: None,
            last_start,
        }
    }

    /// A relaunch is owed at `due` and nothing is spawned yet.
    pub(crate) fn relaunch_due(&mut self, due: Instant) {
        self.due = Some(due);
        self.spawned_at = None;
    }

    /// The relaunched engine was spawned.
    pub(crate) fn spawned(&mut self, at: Instant) {
        self.spawned_at = Some(at);
    }

    /// The relaunched engine is Ready after `took`.
    pub(crate) fn ready(&mut self, took: Duration) {
        self.due = None;
        self.spawned_at = None;
        self.last_start = took;
    }

    /// Seconds until the next bound on the relaunched engine's start still
    /// ahead, from 1 to 59.
    ///
    /// The engine should be Ready as long after its spawn as the last start
    /// took; past that it may wait for memory, up to the start retry window
    /// more; past that the ready timeout ends it. Before the spawn the wait is
    /// the rest of the backoff plus the last start's duration.
    pub(crate) fn retry_after_seconds(&self, now: Instant, ready_timeout: Duration) -> u32 {
        let wait = match self.spawned_at {
            None => {
                let backoff = self
                    .due
                    .map_or(Duration::ZERO, |due| due.saturating_duration_since(now));
                backoff.saturating_add(self.last_start)
            }
            Some(spawned_at) => {
                let since = now.saturating_duration_since(spawned_at);
                let bounds = [
                    self.last_start,
                    self.last_start.saturating_add(START_RETRY_WINDOW),
                    ready_timeout,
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
