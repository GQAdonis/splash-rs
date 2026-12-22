//! The supervisor task: serves on one engine, and when it fails stops it,
//! waits out the restart policy's backoff and starts the next one.

use std::time::Duration;

use splash_protocol::ReadyEvent;
use tokio::sync::{mpsc, watch};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep_until};

use crate::budgets::{CRASH_LOOP_FAILURES, PROBATION};
use crate::clock::RecoveryClock;
use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::launch::{Launched, launch};
use crate::masks::{Answer, Geometry};
use crate::process::EngineProcess;
use crate::restart::{Failure, RestartPolicy};
use crate::serving::{Call, Fatal, Ids, Serving};
use crate::shutdown::Stop;
use crate::state::{EngineState, ReadyInfo};
use crate::stream::Control;

/// The channels the supervisor listens on.
pub(crate) struct Inbox {
    /// From the handle. Its end means the handle was dropped.
    pub(crate) commands: mpsc::Receiver<Call>,
    /// From the request streams.
    pub(crate) controls: mpsc::UnboundedReceiver<Control>,
    /// Stopping must work even when commands are backed up.
    pub(crate) stop: Stop,
}

/// Why serving on one engine ended.
enum ServeEnd {
    Failed(Fatal),
    Shutdown,
}

/// How a recovery ended.
enum RecoverEnd {
    Ready(Box<Launched>),
    GaveUp(String),
    Shutdown,
}

/// Publishes a state and logs the change.
pub(crate) fn publish(state: &watch::Sender<EngineState>, next: EngineState) {
    tracing::info!(state = next.name(), "engine state changed");
    state.send_replace(next);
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
    /// Keep stale jobs charged against the limit across process restarts.
    masks: JoinSet<Answer>,
    policy: RestartPolicy,
    clock: RecoveryClock,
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
        clock: RecoveryClock,
    ) -> Self {
        Self {
            config,
            state,
            inbox,
            controls,
            ids: Ids::new(),
            masks: JoinSet::new(),
            policy: RestartPolicy::default(),
            clock,
            first_context,
        }
    }

    /// Runs until shutdown, the handle's drop, or a failure no relaunch follows.
    pub(crate) async fn run(mut self, mut process: EngineProcess, mut capabilities: ReadyEvent) {
        loop {
            let ready_at = Instant::now();
            let geometry = Geometry {
                vocabulary: capabilities.vocabulary_size,
                rows: capabilities.mask_rows,
            };
            let mut serving = Serving::new(
                process.pid(),
                self.config.pending_limit,
                geometry,
                capabilities.vision,
            );
            let reason = match self.serve(&mut process, &mut serving).await {
                ServeEnd::Failed(reason) => reason,
                ServeEnd::Shutdown => {
                    self.stop(Some(process), serving, None).await;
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
                self.stop(Some(process), serving, Some(reason)).await;
                return;
            };
            self.clock.relaunch_due(failed_at + delay);
            serving.fail_all(&EngineError::Recovering {
                retry_after_seconds: self.clock.retry_after_seconds(),
            });
            match self.recover(process, delay, failed_at).await {
                RecoverEnd::Ready(launched) => {
                    let Launched {
                        process: relaunched,
                        ready,
                        start_duration,
                    } = *launched;
                    self.clock.ready(start_duration);
                    let info = ReadyInfo::new(&ready, relaunched.pid());
                    publish(&self.state, EngineState::Ready(info));
                    capabilities = ready;
                    process = relaunched;
                }
                RecoverEnd::GaveUp(reason) => {
                    self.stop(None, serving, Some(reason)).await;
                    return;
                }
                RecoverEnd::Shutdown => {
                    self.stop(None, serving, None).await;
                    return;
                }
            }
        }
    }

    /// End admission before waiting for the last child.
    async fn stop(
        mut self,
        process: Option<EngineProcess>,
        mut serving: Serving,
        failure: Option<String>,
    ) {
        let (state, error) = match failure {
            Some(reason) => (
                EngineState::Failed {
                    reason: reason.clone(),
                },
                EngineError::Failed { reason },
            ),
            None => (EngineState::Stopped, EngineError::Stopped),
        };
        publish(&self.state, state);
        self.inbox.commands.close();
        serving.fail_all(&error);
        // Drain through None to include sends that acquired a permit just
        // before close. Concurrent shutdown callers share the join handle.
        while let Some(call) = self.inbox.commands.recv().await {
            call.refuse(error.clone());
        }
        if let Some(process) = process {
            let pid = process.pid();
            let exit = process.shutdown(&self.inbox.stop).await;
            tracing::info!(pid, exit = %exit, "engine stopped");
        }
        self.masks.shutdown().await;
    }

    /// Serves on `process` until it fails or a stop is asked for.
    async fn serve(&mut self, process: &mut EngineProcess, serving: &mut Serving) -> ServeEnd {
        let stopping = self.inbox.stop.stopping();
        tokio::pin!(stopping);
        loop {
            if self.inbox.stop.requested() {
                return ServeEnd::Shutdown;
            }
            let wake = serving.next_wake();
            // Every branch is cancellation-safe: `recv` loses no message, a
            // dropped `reserve` only gives up its place in the writer's queue,
            // join_next retains every unselected result, the timer is rebuilt,
            // and the stop signal stays set.
            tokio::select! {
                () = &mut stopping => return ServeEnd::Shutdown,
                signal = process.signals.recv() => {
                    let handled = match signal {
                        Some(signal) => signal
                            .into_event()
                            .map_err(|error| error.to_string())
                            .and_then(|event| serving.on_event(event, &self.ids, &mut self.masks)),
                        None => Err("the engine's reader stopped".to_owned()),
                    };
                    if let Err(reason) = handled {
                        return ServeEnd::Failed(reason);
                    }
                }
                command = self.inbox.commands.recv() => match command {
                    Some(call) if self.inbox.stop.requested() => {
                        call.refuse(EngineError::Stopped);
                        return ServeEnd::Shutdown;
                    }
                    Some(call) => {
                        serving.on_call(call, &mut self.ids, &self.controls);
                    }
                    None => return ServeEnd::Shutdown,
                },
                Some(control) = self.inbox.controls.recv() => serving.end(control),
                Some(result) = self.masks.join_next(), if !self.masks.is_empty() => {
                    serving.mask_ready(result);
                }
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
        let clock: &RecoveryClock = clock;
        let relaunch = Relaunch {
            config,
            state,
            policy,
            clock,
            stop: &inbox.stop,
            relaunch_context: *first_context,
        };
        let work = relaunch.run(failed, delay, failed_at);
        tokio::pin!(work);
        loop {
            // The relaunch is polled by reference and keeps its progress when
            // another branch wins; both `recv` calls are cancellation-safe.
            tokio::select! {
                outcome = &mut work => return outcome,
                Some(call) = inbox.commands.recv() => {
                    if inbox.stop.requested() {
                        call.refuse(EngineError::Stopped);
                    } else {
                        call.refuse(EngineError::Recovering {
                            retry_after_seconds: clock.retry_after_seconds(),
                        });
                    }
                }
                // Every request of the failed engine has ended already.
                Some(_) = inbox.controls.recv() => {}
            }
        }
    }
}

/// The work of one recovery: stop the failed engine, then start engines until
/// one is Ready or the policy gives up.
struct Relaunch<'a> {
    config: &'a EngineConfig,
    state: &'a watch::Sender<EngineState>,
    policy: &'a mut RestartPolicy,
    clock: &'a RecoveryClock,
    stop: &'a Stop,
    relaunch_context: u32,
}

impl Relaunch<'_> {
    /// Returns the Ready engine, or why relaunching stopped.
    async fn run(
        self,
        failed: EngineProcess,
        first_delay: Duration,
        failed_at: Instant,
    ) -> RecoverEnd {
        let Self {
            config,
            state,
            policy,
            clock,
            stop,
            relaunch_context,
        } = self;
        let mut attempt: u32 = 1;
        let mut due = failed_at + first_delay;
        publish(state, EngineState::Recovering { attempt });
        // The old engine is reaped before a new one is spawned. The backoff
        // delays the next start, never the previous stop.
        let pid = failed.pid();
        let exit = failed.terminate(stop).await;
        tracing::info!(pid, exit = %exit, "failed engine stopped");
        loop {
            // A stop cancels only the backoff, never an outstanding reap.
            tokio::select! {
                () = stop.stopping() => return RecoverEnd::Shutdown,
                () = sleep_until(due) => {}
            }
            let launched = launch(
                config,
                Some(relaunch_context),
                stop,
                |spawned_at| clock.spawned(spawned_at),
                |_| {},
            )
            .await;
            let failure = match launched {
                Ok(launched) => return RecoverEnd::Ready(Box::new(launched)),
                Err(_) if stop.requested() => return RecoverEnd::Shutdown,
                Err(failure) => failure,
            };
            let next = policy.after(Failure {
                served: Duration::ZERO,
                start_kind: failure.start_kind,
                spawn_failed: failure.spawn_failed,
            });
            let Some(delay) = next else {
                return RecoverEnd::GaveUp(format!(
                    "relaunching stopped after attempt {attempt}: {}",
                    failure.error
                ));
            };
            attempt = attempt.saturating_add(1);
            due = Instant::now() + delay;
            clock.relaunch_due(due);
            publish(state, EngineState::Recovering { attempt });
        }
    }
}
