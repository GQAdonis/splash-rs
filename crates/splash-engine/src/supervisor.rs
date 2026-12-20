//! The supervisor task: serves on one engine, and when it fails stops it,
//! waits out the restart policy's backoff and starts the next one.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{Instant, sleep_until};

use crate::budgets::{CRASH_LOOP_FAILURES, PROBATION};
use crate::clock::RecoveryClock;
use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::launch::{Launched, launch};
use crate::process::EngineProcess;
use crate::restart::{Failure, RestartPolicy};
use crate::serving::{Call, Fatal, Ids, Serving};
use crate::state::{EngineState, ReadyInfo};
use crate::stream::Control;

/// What the handle sends the supervisor.
pub(crate) enum Command {
    /// Something only a serving engine can do.
    Call(Call),
    /// Stop the engine and the supervisor; answered once both are done.
    Shutdown { reply: oneshot::Sender<()> },
}

/// The two channels the supervisor listens on.
pub(crate) struct Inbox {
    /// From the handle. Its end means the handle was dropped.
    pub(crate) commands: mpsc::Receiver<Command>,
    /// From the request streams.
    pub(crate) controls: mpsc::UnboundedReceiver<Control>,
}

/// Who asked for the stop, if anyone waits for it.
type ShutdownReply = Option<oneshot::Sender<()>>;

/// Why serving on one engine ended.
enum ServeEnd {
    Failed(Fatal),
    Shutdown(ShutdownReply),
}

/// How a recovery ended.
enum RecoverEnd {
    Ready(Box<Launched>),
    GaveUp(String),
    Shutdown(ShutdownReply),
}

/// Publishes a state and logs the change.
pub(crate) fn publish(state: &watch::Sender<EngineState>, next: EngineState) {
    tracing::info!(state = next.name(), "engine state changed");
    state.send_replace(next);
}

/// The clock holds plain data, so a poisoned lock is taken as it is.
fn lock(clock: &Mutex<RecoveryClock>) -> MutexGuard<'_, RecoveryClock> {
    clock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Sleeps until `wake`, or for ever when nothing is due.
async fn sleep_until_due(wake: Option<Instant>) {
    match wake {
        Some(at) => sleep_until(at).await,
        None => std::future::pending::<()>().await,
    }
}

/// The owner of the engine process, the routing table and the restart policy.
pub(crate) struct Supervisor {
    config: EngineConfig,
    state: watch::Sender<EngineState>,
    inbox: Inbox,
    /// Handed to each request stream.
    controls: mpsc::UnboundedSender<Control>,
    ids: Ids,
    policy: RestartPolicy,
    clock: Mutex<RecoveryClock>,
    /// The context the first engine served; every relaunch is planned for it.
    first_context: u32,
}

impl Supervisor {
    /// A supervisor for an engine that just reached Ready for the first time.
    pub(crate) fn new(
        config: EngineConfig,
        state: watch::Sender<EngineState>,
        inbox: Inbox,
        controls: mpsc::UnboundedSender<Control>,
        first_context: u32,
        first_start: Duration,
    ) -> Self {
        Self {
            config,
            state,
            inbox,
            controls,
            ids: Ids::new(),
            policy: RestartPolicy::default(),
            clock: Mutex::new(RecoveryClock::new(first_start)),
            first_context,
        }
    }

    /// Runs until shutdown, the handle's drop, or a failure no relaunch follows.
    pub(crate) async fn run(mut self, mut process: EngineProcess) {
        loop {
            let ready_at = Instant::now();
            let mut serving = Serving::new(self.config.pending_limit);
            let reason = match self.serve(&mut process, &mut serving).await {
                ServeEnd::Failed(reason) => reason,
                ServeEnd::Shutdown(reply) => {
                    serving.fail_all(&EngineError::Stopped);
                    stop(&self.state, Some(process), reply).await;
                    return;
                }
            };
            let failed_at = Instant::now();
            let served = failed_at.saturating_duration_since(ready_at);
            tracing::error!(
                pid = process.pid(),
                served_seconds = served.as_secs(),
                reason = %reason,
                "engine failed"
            );
            let failure = Failure {
                served,
                start_kind: None,
                spawn_failed: false,
            };
            let Some(delay) = self.policy.after(failure) else {
                let reason = format!(
                    "the engine failed {CRASH_LOOP_FAILURES} times in a row, each within {} s of \
                     starting; the last failure: {reason}",
                    PROBATION.as_secs()
                );
                serving.fail_all(&EngineError::Failed {
                    reason: reason.clone(),
                });
                let exit = process.terminate().await;
                tracing::info!(exit = %exit, "failed engine stopped");
                publish(&self.state, EngineState::Failed { reason });
                return;
            };
            lock(&self.clock).relaunch_due(failed_at + delay);
            serving.fail_all(&EngineError::Recovering {
                retry_after_seconds: self.retry_after_seconds(),
            });
            match self.recover(process, delay, failed_at).await {
                RecoverEnd::Ready(launched) => {
                    let Launched {
                        process: relaunched,
                        ready,
                        start_duration,
                    } = *launched;
                    lock(&self.clock).ready(start_duration);
                    let info = ReadyInfo::new(&ready, relaunched.pid());
                    publish(&self.state, EngineState::Ready(info));
                    process = relaunched;
                }
                RecoverEnd::GaveUp(reason) => {
                    publish(&self.state, EngineState::Failed { reason });
                    return;
                }
                RecoverEnd::Shutdown(reply) => {
                    stop(&self.state, None, reply).await;
                    return;
                }
            }
        }
    }

    fn retry_after_seconds(&self) -> u32 {
        lock(&self.clock).retry_after_seconds(Instant::now(), self.config.ready_timeout)
    }

    /// Serves on `process` until it fails or a stop is asked for.
    async fn serve(&mut self, process: &mut EngineProcess, serving: &mut Serving) -> ServeEnd {
        loop {
            let wake = serving.next_wake();
            // Every branch is cancellation-safe: `recv` loses no message, a
            // dropped `reserve` only gives up its place in the writer's queue,
            // and the timer is rebuilt from `next_wake` on each turn.
            tokio::select! {
                signal = process.signals.recv() => {
                    let handled = match signal {
                        Some(signal) => signal
                            .into_event()
                            .map_err(|error| error.to_string())
                            .and_then(|event| serving.on_event(event, &self.ids)),
                        None => Err("the engine's reader stopped".to_owned()),
                    };
                    if let Err(reason) = handled {
                        return ServeEnd::Failed(reason);
                    }
                }
                command = self.inbox.commands.recv() => match command {
                    Some(Command::Call(call)) => {
                        serving.on_call(call, &mut self.ids, &self.controls);
                    }
                    Some(Command::Shutdown { reply }) => return ServeEnd::Shutdown(Some(reply)),
                    None => return ServeEnd::Shutdown(None),
                },
                Some(control) = self.inbox.controls.recv() => serving.end(control),
                permit = process.frames.reserve(), if serving.has_outbound() => match permit {
                    Ok(permit) => {
                        if let Some(frame) = serving.pop_outbound() {
                            permit.send(frame);
                        }
                    }
                    Err(_) => return ServeEnd::Failed("the engine's input closed".to_owned()),
                },
                () = sleep_until_due(wake) => {
                    if let Err(reason) = serving.on_timer(Instant::now(), &mut self.ids) {
                        return ServeEnd::Failed(reason);
                    }
                }
            }
        }
    }

    /// Stops the failed engine and relaunches under the restart policy, while
    /// answering every call with `Recovering`.
    async fn recover(
        &mut self,
        failed: EngineProcess,
        delay: Duration,
        failed_at: Instant,
    ) -> RecoverEnd {
        let Self {
            config,
            state,
            inbox,
            policy,
            clock,
            first_context,
            ..
        } = self;
        let config: &EngineConfig = config;
        let state: &watch::Sender<EngineState> = state;
        let clock: &Mutex<RecoveryClock> = clock;
        let relaunch = Relaunch {
            config,
            state,
            policy,
            clock,
            relaunch_context: *first_context,
        };
        let work = relaunch.run(failed, delay, failed_at);
        tokio::pin!(work);
        loop {
            // The relaunch is polled by reference and keeps its progress when
            // another branch wins; both `recv` calls are cancellation-safe.
            tokio::select! {
                outcome = &mut work => {
                    return match outcome {
                        Ok(launched) => RecoverEnd::Ready(Box::new(launched)),
                        Err(reason) => RecoverEnd::GaveUp(reason),
                    };
                }
                command = inbox.commands.recv() => match command {
                    Some(Command::Call(call)) => {
                        let retry_after_seconds =
                            lock(clock).retry_after_seconds(Instant::now(), config.ready_timeout);
                        call.refuse(EngineError::Recovering { retry_after_seconds });
                    }
                    // Dropping the relaunch kills whichever engine it holds.
                    Some(Command::Shutdown { reply }) => return RecoverEnd::Shutdown(Some(reply)),
                    None => return RecoverEnd::Shutdown(None),
                },
                // Every request of the failed engine has ended already.
                Some(_) = inbox.controls.recv() => {}
            }
        }
    }
}

/// Stops the engine, if one runs, and publishes `Stopped`.
async fn stop(
    state: &watch::Sender<EngineState>,
    process: Option<EngineProcess>,
    reply: ShutdownReply,
) {
    if let Some(process) = process {
        let pid = process.pid();
        let exit = process.shutdown().await;
        tracing::info!(pid, exit = %exit, "engine stopped");
    }
    publish(state, EngineState::Stopped);
    if let Some(reply) = reply {
        // The caller may have stopped waiting.
        let _ = reply.send(());
    }
}

/// The work of one recovery: stop the failed engine, then start engines until
/// one is Ready or the policy gives up.
struct Relaunch<'a> {
    config: &'a EngineConfig,
    state: &'a watch::Sender<EngineState>,
    policy: &'a mut RestartPolicy,
    clock: &'a Mutex<RecoveryClock>,
    relaunch_context: u32,
}

impl Relaunch<'_> {
    /// Returns the Ready engine, or why relaunching stopped.
    async fn run(
        self,
        failed: EngineProcess,
        first_delay: Duration,
        failed_at: Instant,
    ) -> Result<Launched, String> {
        let Self {
            config,
            state,
            policy,
            clock,
            relaunch_context,
        } = self;
        let mut attempt: u32 = 1;
        let mut due = failed_at + first_delay;
        publish(
            state,
            EngineState::Recovering {
                attempt,
                retry_in: first_delay,
            },
        );
        // The old engine is reaped before a new one is spawned. The backoff
        // delays the next start, never the previous stop.
        let pid = failed.pid();
        let exit = failed.terminate().await;
        tracing::info!(pid, exit = %exit, "failed engine stopped");
        loop {
            sleep_until(due).await;
            let launched = launch(
                config,
                Some(relaunch_context),
                std::future::pending(),
                |spawned_at| lock(clock).spawned(spawned_at),
                |_| {},
            )
            .await;
            let failure = match launched {
                Ok(launched) => return Ok(launched),
                Err(failure) => failure,
            };
            let next = policy.after(Failure {
                served: Duration::ZERO,
                start_kind: failure.start_kind,
                spawn_failed: failure.spawn_failed,
            });
            let Some(delay) = next else {
                return Err(format!(
                    "relaunching stopped after attempt {attempt}: {}",
                    failure.error
                ));
            };
            attempt = attempt.saturating_add(1);
            due = Instant::now() + delay;
            lock(clock).relaunch_due(due);
            publish(
                state,
                EngineState::Recovering {
                    attempt,
                    retry_in: delay,
                },
            );
        }
    }
}
