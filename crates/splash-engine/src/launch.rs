//! One start of the engine, from spawn to Ready.

use std::time::Duration;

use splash_protocol::{Event, ReadyEvent, StartFailureKind, WarmingEvent};
use tokio::time::{Instant, timeout};

use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::process::{EngineProcess, ProcessSignal};
use crate::restart::is_permanent;
use crate::shutdown::Stop;

/// An engine that reached Ready.
pub(crate) struct Launched {
    /// The running engine.
    pub(crate) process: EngineProcess,
    /// Its Ready frame.
    pub(crate) ready: ReadyEvent,
    /// How long the start took from spawn to Ready.
    pub(crate) start_duration: Duration,
}

/// A start that did not reach Ready. Its process is already stopped and reaped.
pub(crate) struct LaunchFailure {
    /// What the caller is told.
    pub(crate) error: EngineError,
    /// The kind of the engine's StartFailed, when it sent one.
    pub(crate) start_kind: Option<StartFailureKind>,
    /// The executable could not be started at all.
    pub(crate) spawn_failed: bool,
}

impl LaunchFailure {
    fn after_spawn(error: EngineError) -> Self {
        Self {
            error,
            start_kind: None,
            spawn_failed: false,
        }
    }
}

/// Spawns the engine and waits up to the configured ready timeout for Ready.
///
/// `on_spawn` is told when the process was spawned and `on_warming` each
/// warm-up step. A start that fails is stopped and reaped before this returns.
pub(crate) async fn launch<S, W>(
    config: &EngineConfig,
    relaunch_context: Option<u32>,
    stop: &Stop,
    on_spawn: S,
    on_warming: W,
) -> Result<Launched, LaunchFailure>
where
    S: FnOnce(Instant),
    W: Fn(WarmingEvent),
{
    if stop.requested() {
        return Err(LaunchFailure::after_spawn(EngineError::Stopped));
    }
    let mut process =
        EngineProcess::spawn(config, relaunch_context).map_err(|error| LaunchFailure {
            error,
            start_kind: None,
            spawn_failed: true,
        })?;
    on_spawn(process.spawned_at);
    // Dropping the read only abandons a pending recv. This task retains the
    // process and the ownership guard until termination has finished.
    let outcome = tokio::select! {
        biased;
        () = stop.stopping() => {
            process.terminate(stop).await;
            return Err(LaunchFailure::after_spawn(EngineError::Stopped));
        }
        result = timeout(config.ready_timeout, await_ready(&mut process, &on_warming)) => result,
    };
    let failure = match outcome {
        Ok(Ok(ready)) => {
            let start_duration = process.spawned_at.elapsed();
            tracing::info!(
                pid = process.pid(),
                start_ms = u64::try_from(start_duration.as_millis()).unwrap_or(u64::MAX),
                lanes = ready.max_concurrent_requests,
                max_context_tokens = ready.max_context_tokens,
                "engine ready"
            );
            return Ok(Launched {
                process,
                ready,
                start_duration,
            });
        }
        Ok(Err(failure)) => failure,
        Err(_) => LaunchFailure::after_spawn(EngineError::ReadyTimeout {
            seconds: config.ready_timeout.as_secs(),
        }),
    };
    let pid = process.pid();
    let exit = process.terminate(stop).await;
    tracing::warn!(pid, error = %failure.error, exit = %exit, "engine start failed");
    Err(failure)
}

/// Reads events until Ready or the start's failure. Before Ready the engine
/// sends nothing but Warming, and StartFailed in Ready's place.
async fn await_ready<W>(
    process: &mut EngineProcess,
    on_warming: &W,
) -> Result<ReadyEvent, LaunchFailure>
where
    W: Fn(WarmingEvent),
{
    loop {
        let Some(signal) = process.signals.recv().await else {
            return Err(LaunchFailure::after_spawn(EngineError::Io {
                message: "the engine's reader stopped before Ready".to_owned(),
            }));
        };
        match signal {
            ProcessSignal::Event(Event::Warming(warming), ..) => on_warming(warming),
            ProcessSignal::Event(Event::Ready(ready), ..) => return Ok(ready),
            ProcessSignal::Event(Event::StartFailed(failed), ..) => {
                return Err(LaunchFailure {
                    error: EngineError::StartFailed {
                        kind: failed.kind,
                        permanent: is_permanent(failed.kind),
                    },
                    start_kind: Some(failed.kind),
                    spawn_failed: false,
                });
            }
            ProcessSignal::Event(event, ..) => {
                return Err(LaunchFailure::after_spawn(EngineError::Protocol {
                    message: format!("a {} frame arrived before Ready", event.frame_type()),
                }));
            }
            other => {
                let error = match other.into_event() {
                    Err(error) => error,
                    Ok((event, ..)) => EngineError::Protocol {
                        message: format!("a {} frame arrived before Ready", event.frame_type()),
                    },
                };
                return Err(LaunchFailure::after_spawn(error));
            }
        }
    }
}
