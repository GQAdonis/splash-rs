//! A Managed invocation shares one capacity slot, absolute deadline and
//! cancellation signal across preparation, native dispatch and validation.

mod prepare;
mod project;

use std::num::NonZeroUsize;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use splash_chat::{ChatError, ModelFiles, ResolvedSampling};
use splash_engine::{Engine, EngineError, EngineState, ProcessEngine, ReadyInfo, Sampling};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::Instant;

use crate::error::{BUSY_RETRY_SECONDS, Error};
use crate::home::blocking;
use crate::observation::{Hooks, Observation, WorkerStage};
use crate::stream::{ChatStream, deadline_error};
use crate::{ChatRequest, Event, PatternLimits};

pub(crate) struct Generation {
    model: Arc<prepare::Model>,
    capacity: Arc<Semaphore>,
    limits: PatternLimits,
}

impl Generation {
    pub(crate) fn new(
        files: ModelFiles,
        salt: u128,
        pending: NonZeroUsize,
        limits: PatternLimits,
    ) -> Self {
        Self {
            model: Arc::new(prepare::Model::new(files, salt)),
            capacity: Arc::new(Semaphore::new(pending.get().min(Semaphore::MAX_PERMITS))),
            limits,
        }
    }

    pub(crate) async fn start(
        &self,
        engine: &ProcessEngine,
        ready: ReadyInfo,
        mut request: ChatRequest,
        deadline: Instant,
    ) -> Result<ChatStream, Error> {
        // Bound jobs before even the first decode. A cancelled worker still
        // counts until its CPU work, input and active writes have gone away.
        let permit = Arc::clone(&self.capacity)
            .try_acquire_owned()
            .map_err(|_| Error::EngineBusy { retry_after_seconds: BUSY_RETRY_SECONDS })?;
        let job = Arc::new(Job {
            permit: Some(permit),
            hooks: std::mem::take(&mut request.hooks),
            deadline,
            cancelled: Arc::new(AtomicBool::new(false)),
            limits: self.limits,
        });
        let model = Arc::clone(&self.model);
        let profile = ready.clone();
        let mut prepared = job
            .run(WorkerStage::Prepare, move |job| model.prepare(request, &profile, job))
            .await?;
        // A relaunch can change the context or mask geometry. Never submit
        // bytes prepared for an obsolete Ready profile to the new child.
        if engine.state() != EngineState::Ready(ready) {
            return Err(Error::NotReady);
        }
        if let Some(reservation) = &job.hooks.reservation {
            reservation.retain_with_image_sources(prepared.image_source_bytes)?;
        }
        job.check()?;
        prepared.options.retention = Some(job.clone());
        prepared.request.deadline = deadline.saturating_duration_since(Instant::now());
        let stream = engine
            .submit_with(prepared.request, prepared.options)
            .await
            .map_err(engine_error)?;
        let request_id = stream.request_id();
        job.hooks.emit(Observation::Submitted { request_id });
        tracing::debug!(request_id, "request submitted");
        Ok(ChatStream::spawn(deadline, move |sender| async move {
            let result = prepared.output.drive(stream, &sender, &job).await;
            // Release the engine stream and worker slot before a slow
            // consumer can delay the terminal notification.
            drop(job);
            let _ = sender.send(result.map(Event::Done)).await;
        }))
    }
}

struct Job {
    permit: Option<OwnedSemaphorePermit>,
    hooks: Hooks,
    deadline: Instant,
    cancelled: Arc<AtomicBool>,
    limits: PatternLimits,
}

impl Job {
    fn check(&self) -> Result<(), Error> {
        if Instant::now() >= self.deadline {
            Err(deadline_error())
        } else if self.cancelled.load(Ordering::Acquire) {
            Err(Error::Stopped)
        } else {
            Ok(())
        }
    }

    /// One blocking task at a time per admitted invocation. Dropping its
    /// awaiter cannot interrupt synchronous code, so keep the lease in the
    /// closure and signal cancellation for the next cooperative boundary.
    async fn run<T, F>(self: &Arc<Self>, stage: WorkerStage, work: F) -> Result<T, Error>
    where
        T: Send + 'static,
        F: FnOnce(&Job) -> Result<T, Error> + Send + 'static,
    {
        let mut guard = CancelWorker(Some(self));
        let job = Arc::clone(self);
        let result = blocking(move || {
            // Own the stage inputs before the first cancellation check so
            // an early exit drops them while the worker still holds its job.
            let run_stage = work;
            job.check()?;
            job.hooks.emit(Observation::WorkerStarted(stage));
            let result = run_stage(&job);
            job.hooks.emit(Observation::WorkerReleased(stage));
            job.check()?;
            // A cancelled awaiter may leave a prepared RGB buffer in the
            // task result. Drop that buffer before its last reservation.
            result.map(|value| (value, job))
        }).await;
        guard.0 = None;
        result?.map(|(value, _job)| value)
    }
}

struct CancelWorker<'a>(Option<&'a Job>);

impl Drop for CancelWorker<'_> {
    fn drop(&mut self) {
        if let Some(job) = self.0 {
            job.cancelled.store(true, Ordering::Release);
            job.hooks.emit(Observation::CancelRequested);
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        drop(self.hooks.reservation.take());
        drop(self.permit.take());
        self.hooks.emit(Observation::CapacityReleased);
    }
}

/// The sampling of an engine request; the seed travels beside it.
fn to_engine_sampling(sampling: ResolvedSampling) -> Sampling {
    Sampling {
        temperature: sampling.temperature,
        top_p: sampling.top_p,
        top_k: sampling.top_k,
        presence_penalty: sampling.presence_penalty,
        frequency_penalty: sampling.frequency_penalty,
        repetition_penalty: sampling.repetition_penalty,
        min_p: sampling.min_p,
    }
}

/// A chat layer failure while the library starts.
pub(crate) fn chat_start_error(error: &ChatError) -> Error {
    Error::Start {
        message: error.to_string(),
    }
}

/// A chat layer failure while a request is prepared or decoded.
pub(crate) fn chat_request_error(error: ChatError) -> Error {
    match error {
        ChatError::DocumentUnavailable => Error::DocumentUnavailable,
        ChatError::ConstraintFailed => Error::ConstraintFailed,
        ChatError::OutputValidationFailed => Error::OutputValidationFailed,
        ChatError::InvalidOutput { .. } => Error::InvalidOutput,
        ChatError::MediaCancelled => Error::Stopped,
        source @ ChatError::SourcePixels { .. } => Error::InvalidRequest {
            field: "messages".to_owned(),
            message: source.to_string(),
        },
        ChatError::InvalidMessages { reason } => Error::InvalidRequest {
            field: "messages".to_owned(),
            message: reason.to_owned(),
        },
        ChatError::InvalidField { field, requirement } => Error::InvalidRequest {
            field: field.to_owned(),
            message: format!("{field} must be {requirement}"),
        },
        ChatError::ContextLength {
            prompt_tokens,
            limit,
        } => Error::ContextLength {
            prompt_tokens,
            limit,
        },
        other => Error::Internal {
            message: other.to_string(),
        },
    }
}

/// An engine failure while the library starts.
pub(crate) fn engine_start_error(error: &EngineError) -> Error {
    Error::Start {
        message: error.to_string(),
    }
}

/// An engine failure of a call made after the start.
pub(crate) fn engine_error(error: EngineError) -> Error {
    match error {
        EngineError::Busy => Error::EngineBusy {
            retry_after_seconds: BUSY_RETRY_SECONDS,
        },
        EngineError::Recovering {
            retry_after_seconds,
        } => Error::EngineRecovering {
            retry_after_seconds,
        },
        EngineError::Failed { reason } => Error::EngineFailed { reason },
        EngineError::Request {
            code,
            message,
            retryable,
            retry_after_seconds,
            fits_tokens: _,
        } => Error::EngineRequest {
            code,
            message,
            retryable,
            retry_after_seconds,
        },
        EngineError::Stopped => Error::Stopped,
        EngineError::Protocol { message } | EngineError::Io { message } => {
            Error::Internal { message }
        }
        other @ (EngineError::Spawn { .. }
        | EngineError::StartFailed { .. }
        | EngineError::ReadyTimeout { .. }) => Error::Start {
            message: other.to_string(),
        },
    }
}
