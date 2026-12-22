//! Every time limit and count the supervisor holds the engine to.
//!
//! The first group is the engine's own budgets (`runtime/Supervision.hpp`,
//! mirrored by `SUPERVISION` in `server/protocol.py` and pinned by the
//! `supervision` line of `dev/tests/engine/protocol_golden.txt`). The rest is
//! derived from them the way `server/supervision.py` derives its thresholds.

use std::time::Duration;

/// A GPU command that makes no progress this long fails the engine.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(120);
/// The longest one iteration of the engine's loop takes.
const LOOP_STALL: Duration = Duration::from_secs(30);
/// Time the native engine allows for a complete mask reply.
pub(crate) const MASK_WAIT: Duration = Duration::from_secs(5);
/// From a stop signal to the engine's exit.
pub(crate) const STOP: Duration = Duration::from_secs(15);
/// An engine that fails sooner than this after Ready is short-lived.
pub(crate) const PROBATION: Duration = Duration::from_secs(60);
/// How long a start waits for memory the host or Metal refused.
pub(crate) const START_RETRY_WINDOW: Duration = Duration::from_secs(30);

/// A status or release request unanswered this long fails the engine.
pub(crate) const STATUS_ANSWER: Duration = LOOP_STALL;
/// A frame write that has not finished after this long fails the engine.
pub(crate) const WRITE_PROGRESS: Duration = LOOP_STALL;
/// A Cancel or Stop the engine leaves without a terminal this long fails it.
pub(crate) const END_ACKNOWLEDGEMENT: Duration =
    Duration::from_secs(COMMAND_TIMEOUT.as_secs() + LOOP_STALL.as_secs());
/// How often the engine's loop is asked for its status while requests are pending.
pub(crate) const LIVENESS_INTERVAL: Duration = Duration::from_secs(10);
/// How long a start may take from spawn to Ready, unless configured otherwise.
pub(crate) const DEFAULT_READY_TIMEOUT: Duration = Duration::from_secs(600);

/// The second relaunch in a row waits this long; each later one twice as long.
pub(crate) const BACKOFF_BASE: Duration = Duration::from_secs(5);
/// The longest relaunch backoff.
pub(crate) const BACKOFF_CAP: Duration = PROBATION;
/// How often the backoff doubles before it reaches its cap: ceil(log2(60 / 5)).
pub(crate) const BACKOFF_DOUBLINGS: u32 = 4;
/// The short-lived failure in a row that stops the relaunches.
pub(crate) const CRASH_LOOP_FAILURES: u32 = 2 + BACKOFF_DOUBLINGS;
/// The longest retry hint given while the engine recovers, in seconds.
pub(crate) const RETRY_AFTER_LIMIT_SECONDS: u32 = 59;
