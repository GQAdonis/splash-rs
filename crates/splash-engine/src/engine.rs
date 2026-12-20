//! The public handle: the `Engine` trait and its child-process implementation.

use std::fmt;

use futures::future::BoxFuture;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;

use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::launch::launch;
use crate::request::GenerationRequest;
use crate::serving::Call;
use crate::state::{EngineState, EngineStatus, ReadyInfo};
use crate::stream::RequestStream;
use crate::supervisor::{Command, Inbox, Supervisor, publish};

/// Commands that may wait for the supervisor before a caller waits.
const COMMAND_QUEUE: usize = 64;

/// An engine that turns token prompts into token streams.
///
/// The trait is object-safe: hosts hold an `Arc<dyn Engine>`.
pub trait Engine: Send + Sync {
    /// Submits a request. The returned stream yields its events and ends with
    /// exactly one terminal event.
    ///
    /// Fails with [`EngineError::Recovering`] while the engine is being
    /// relaunched, [`EngineError::Failed`] once it is no longer relaunched,
    /// [`EngineError::Stopped`] after shutdown, and [`EngineError::Request`]
    /// for a request this side refuses to encode or whose deadline has passed.
    fn submit(
        &self,
        request: GenerationRequest,
    ) -> BoxFuture<'_, Result<RequestStream, EngineError>>;

    /// Asks the engine for its status document and waits for the answer.
    fn status(&self) -> BoxFuture<'_, Result<EngineStatus, EngineError>>;

    /// Asks the engine to release its weights. The engine does so only while
    /// it holds no request and no restore is under way; otherwise this fails
    /// with a retryable [`EngineError::Request`] whose code is `engine_busy`.
    fn release_memory(&self) -> BoxFuture<'_, Result<(), EngineError>>;

    /// The current state.
    fn state(&self) -> EngineState;

    /// A receiver that sees every later state.
    fn subscribe(&self) -> watch::Receiver<EngineState>;

    /// Ends every pending request with [`EngineError::Stopped`], stops the
    /// engine and returns once it has exited or the stop budgets have run out.
    fn shutdown(&self) -> BoxFuture<'_, ()>;
}

/// The engine as a supervised child process on pipes.
///
/// Dropping the handle stops the engine: the supervisor closes its stdin, on
/// which the engine exits, and escalates to SIGTERM and SIGKILL. If the
/// runtime itself goes away first, the child is killed (`kill_on_drop`). If the
/// host process dies, the kernel closes the pipe and the engine exits on the
/// end of its input.
pub struct ProcessEngine {
    commands: mpsc::Sender<Command>,
    state: watch::Receiver<EngineState>,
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
        let (state, state_receiver) = watch::channel(EngineState::Starting {
            steps_done: 0,
            steps: 0,
        });
        let launched = launch(
            &config,
            None,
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
        .await
        .map_err(|failure| failure.error)?;
        let info = ReadyInfo::new(&launched.ready, launched.process.pid());
        let first_context = info.max_context_tokens;
        publish(&state, EngineState::Ready(info));
        let (commands, command_receiver) = mpsc::channel(COMMAND_QUEUE);
        let (controls, control_receiver) = mpsc::unbounded_channel();
        let inbox = Inbox {
            commands: command_receiver,
            controls: control_receiver,
        };
        let supervisor = Supervisor::new(
            config,
            state,
            inbox,
            controls,
            first_context,
            launched.start_duration,
        );
        // The task ends by itself when this handle is dropped or shut down.
        tokio::spawn(supervisor.run(launched.process));
        Ok(Self {
            commands,
            state: state_receiver,
        })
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
        let command = Command::Call(make(reply));
        if self.commands.send(command).await.is_err() {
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
        let received_at = Instant::now();
        Box::pin(self.call(move |reply| Call::Submit {
            request,
            received_at,
            reply,
        }))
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
        self.state.clone()
    }

    fn shutdown(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let (reply, stopped) = oneshot::channel();
            if self.commands.send(Command::Shutdown { reply }).await.is_ok() {
                // An error here means the supervisor ended, which is the stop.
                let _ = stopped.await;
            }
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
