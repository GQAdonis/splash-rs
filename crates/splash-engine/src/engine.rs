//! The public handle: the `Engine` trait and its child-process implementation.

use std::fmt;

use futures::future::BoxFuture;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use crate::clock::RecoveryClock;
use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::launch::launch;
use crate::request::{GenerationOptions, GenerationRequest};
use crate::serving::Call;
use crate::shutdown::{Shutdown, Stop};
use crate::state::{EngineState, EngineStatus, ReadyInfo};
use crate::stream::RequestStream;
use crate::supervisor::{Inbox, Supervisor, publish};

/// Commands that may wait for the supervisor before a caller waits.
const COMMAND_QUEUE: usize = 64;

/// An engine that turns token prompts into token streams.
///
/// The trait is object-safe: hosts hold an `Arc<dyn Engine>`.
pub trait Engine: Send + Sync {
    /// Submits a request. The returned stream yields its events and ends with
    /// exactly one terminal event.
    ///
    /// Fails with retryable [`EngineError::Busy`] when admission is full,
    /// [`EngineError::Recovering`] while the engine is being
    /// relaunched, [`EngineError::Failed`] once it is no longer relaunched,
    /// [`EngineError::Stopped`] after shutdown, and [`EngineError::Request`]
    /// for a request this side refuses to encode or whose deadline has passed.
    fn submit(
        &self,
        request: GenerationRequest,
    ) -> BoxFuture<'_, Result<RequestStream, EngineError>>;

    /// Asks the engine for its status document and waits for the answer.
    /// Returns [`EngineError::Busy`] when control admission is full.
    fn status(&self) -> BoxFuture<'_, Result<EngineStatus, EngineError>>;

    /// Asks the engine to release its weights. The engine does so only while
    /// it holds no request and no restore is under way; otherwise this fails
    /// with a retryable [`EngineError::Request`] whose code is `engine_busy`.
    /// Returns [`EngineError::Busy`] when control admission is full.
    fn release_memory(&self) -> BoxFuture<'_, Result<(), EngineError>>;

    /// The current state.
    fn state(&self) -> EngineState;

    /// A receiver with the current state marked seen. Subsequent changes
    /// wake the receiver and may coalesce into the latest state.
    fn subscribe(&self) -> watch::Receiver<EngineState>;

    /// Ends every pending request with [`EngineError::Stopped`], stops the
    /// engine and returns once it has exited or the stop budgets have run out.
    fn shutdown(&self) -> BoxFuture<'_, ()>;
}

/// The engine as a supervised child process on pipes.
///
/// Dropping the handle stops the engine: the supervisor closes its stdin, on
/// which the engine exits, and escalates to SIGTERM and SIGKILL. If the
/// runtime goes away first, drop requests a kill only for a confirmed live child. If the
/// host process dies, the kernel closes the pipe and the engine exits on the
/// end of its input.
pub struct ProcessEngine {
    commands: mpsc::Sender<Call>,
    state: watch::Receiver<EngineState>,
    shutdown: Shutdown,
    clock: RecoveryClock,
}

impl Drop for ProcessEngine {
    fn drop(&mut self) {
        self.shutdown.request();
    }
}

/// Unwinding must not leave a stale Ready value in an attached watch.
struct PublishedState(watch::Sender<EngineState>);

impl Drop for PublishedState {
    fn drop(&mut self) {
        if std::thread::panicking() {
            tracing::error!("engine supervisor panicked");
            publish(
                &self.0,
                EngineState::Failed {
                    reason: "engine supervisor panicked".to_owned(),
                },
            );
        }
    }
}

impl ProcessEngine {
    /// Starts the engine and returns once it is Ready.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Spawn`] when the executable cannot be started,
    /// [`EngineError::StartFailed`] with the engine's kind when it refuses the
    /// start, [`EngineError::ReadyTimeout`] when Ready does not arrive within
    /// the configured timeout, and [`EngineError::Protocol`] or
    /// [`EngineError::Io`] when its output breaks off. A failed first start is
    /// not retried, and its process is stopped before this returns.
    pub async fn start(config: EngineConfig) -> Result<Self, EngineError> {
        Self::start_with_guard(config, ()).await
    }

    /// Starts the engine while holding a host-supplied ownership guard.
    ///
    /// The supervisor owns the guard from first launch through teardown, even
    /// if the caller drops the startup future or the returned handle.
    ///
    /// # Errors
    ///
    /// Returns the same startup errors as [`Self::start`].
    pub async fn start_with_guard(
        config: EngineConfig,
        guard: impl Send + 'static,
    ) -> Result<Self, EngineError> {
        Self::start_with_shutdown(config, guard, Shutdown::default()).await
    }

    /// Starts a guarded engine with a stop handle available before Ready.
    ///
    /// # Errors
    ///
    /// Returns startup errors as in [`Self::start`] or [`EngineError::Stopped`]
    /// if the host has stopped the engine or reused its shutdown handle.
    pub async fn start_with_shutdown(
        config: EngineConfig,
        guard: impl Send + 'static,
        shutdown: Shutdown,
    ) -> Result<Self, EngineError> {
        let (started, result) = oneshot::channel();
        let (state, state_receiver) = watch::channel(EngineState::Starting {
            steps_done: 0,
            steps: 0,
        });
        let (commands, command_receiver) = mpsc::channel(COMMAND_QUEUE);
        let clock = RecoveryClock::new(config.ready_timeout);
        let supervisor_clock = clock.clone();
        shutdown.start(move |stop| async move {
            let _guard = guard;
            let _published = PublishedState(state.clone());
            Self::supervise(config, state, command_receiver, started, stop, supervisor_clock).await;
        })?;
        // Construct the owner before awaiting Ready. Dropping the startup
        // future now signals the same stop as dropping a running engine.
        let engine = Self {
            commands,
            state: state_receiver,
            shutdown,
            clock,
        };
        // A stop can interrupt a launch stuck reaping its failed child. Only
        // the oneshot wait is cancelled here, never the supervisor itself.
        let outcome = tokio::select! {
            result = result => result.unwrap_or_else(|_| Err(engine.ended_error())),
            () = engine.shutdown.stopping() => Err(EngineError::Stopped),
        };
        if let Err(error) = outcome {
            engine.shutdown.request();
            engine.shutdown.wait().await;
            return Err(error);
        }
        Ok(engine)
    }

    /// While recovering, estimate seconds until the next startup bound using
    /// the previous load time, remaining backoff and elapsed launch time.
    #[must_use]
    pub fn retry_after_seconds(&self) -> u32 {
        self.clock.retry_after_seconds()
    }

    /// Request shutdown and return whether cleanup was confirmed.
    pub async fn shutdown_confirmed(&self) -> bool {
        self.shutdown.request();
        self.shutdown.wait_confirmed().await
    }

    async fn supervise(
        config: EngineConfig,
        state: watch::Sender<EngineState>,
        commands: mpsc::Receiver<Call>,
        started: oneshot::Sender<Result<(), EngineError>>,
        stop: Stop,
        clock: RecoveryClock,
    ) {
        let launched = launch(
            &config,
            None,
            &stop,
            |_| {},
            |warming| {
                publish(
                    &state,
                    EngineState::Starting {
                        steps_done: warming.steps_done,
                        steps: warming.steps,
                    },
                );
            },
        )
        .await;
        let launched = match launched {
            Ok(launched) => launched,
            Err(failure) => {
                let _ = started.send(Err(failure.error));
                return;
            }
        };
        let info = ReadyInfo::new(&launched.ready, launched.process.pid());
        let first_context = info.max_context_tokens;
        clock.ready(launched.start_duration);
        publish(&state, EngineState::Ready(info));
        let (controls, control_receiver) = mpsc::unbounded_channel();
        let inbox = Inbox {
            commands,
            controls: control_receiver,
            stop,
        };
        let supervisor = Supervisor::new(config, state, inbox, controls, first_context, clock);
        let _ = started.send(Ok(()));
        supervisor.run(launched.process, launched.ready).await;
    }

    /// Submits with request-local constraints, thinking controls or frame observation.
    ///
    /// # Errors
    ///
    /// Same as [`Engine::submit`], including refusal of invalid option combinations.
    pub fn submit_with(
        &self,
        request: GenerationRequest,
        options: GenerationOptions,
    ) -> BoxFuture<'_, Result<RequestStream, EngineError>> {
        let received_at = Instant::now();
        Box::pin(self.call(move |reply| Call::Submit {
            request: Box::new((request, options)),
            received_at,
            reply,
        }))
    }

    /// What a caller is told once the supervisor no longer answers.
    fn ended_error(&self) -> EngineError {
        match &*self.state.borrow() {
            EngineState::Failed { reason } => EngineError::Failed {
                reason: reason.clone(),
            },
            _ => EngineError::Stopped,
        }
    }

    /// Sends one call to the supervisor and waits for its answer.
    async fn call<T, F>(&self, make: F) -> Result<T, EngineError>
    where
        T: Send,
        F: FnOnce(oneshot::Sender<Result<T, EngineError>>) -> Call + Send,
    {
        let (reply, answer) = oneshot::channel();
        if self.commands.send(make(reply)).await.is_err() {
            return Err(self.ended_error());
        }
        match answer.await {
            Ok(result) => result,
            Err(_) => Err(self.ended_error()),
        }
    }
}

impl Engine for ProcessEngine {
    fn submit(
        &self,
        request: GenerationRequest,
    ) -> BoxFuture<'_, Result<RequestStream, EngineError>> {
        self.submit_with(request, GenerationOptions::default())
    }

    fn status(&self) -> BoxFuture<'_, Result<EngineStatus, EngineError>> {
        Box::pin(self.call(|reply| Call::Status { reply }))
    }

    fn release_memory(&self) -> BoxFuture<'_, Result<(), EngineError>> {
        Box::pin(self.call(|reply| Call::Release { reply }))
    }

    fn state(&self) -> EngineState {
        self.state.borrow().clone()
    }

    fn subscribe(&self) -> watch::Receiver<EngineState> {
        let mut receiver = self.state.clone();
        receiver.mark_unchanged();
        receiver
    }

    fn shutdown(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let _ = self.shutdown_confirmed().await;
        })
    }
}

impl fmt::Debug for ProcessEngine {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ProcessEngine")
            .field("state", &*self.state.borrow())
            .finish_non_exhaustive()
    }
}
