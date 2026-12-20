//! The public handle.

use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt;
use futures::future::BoxFuture;
use tokio::time::{Instant, sleep};

use crate::builder::SplashBuilder;
use crate::error::Error;
use crate::status::Status;
use crate::stream::{ChatStream, before_deadline};
use crate::types::{ChatOutput, ChatRequest, EngineMode, Event};

/// What an engine mode provides to the handle.
pub(crate) trait Backend: Send + Sync {
    /// The mode in use.
    fn mode(&self) -> EngineMode;

    /// The served model's id.
    fn model_id(&self) -> &str;

    /// Whether the engine is known to be ready, without asking it.
    fn is_ready(&self) -> bool;

    /// Starts one chat request that must finish by `deadline`.
    fn chat_stream(
        &self,
        request: ChatRequest,
        deadline: Instant,
    ) -> BoxFuture<'_, Result<ChatStream, Error>>;

    /// The engine's state.
    fn status(&self) -> BoxFuture<'_, Result<Status, Error>>;

    /// Asks the engine to release its weights.
    fn release_memory(&self) -> BoxFuture<'_, Result<(), Error>>;

    /// Writes the server's listening address into the discovery record.
    fn publish_address(&self, address: SocketAddr) -> BoxFuture<'_, Result<(), Error>>;

    /// Stops what this handle owns.
    fn shutdown(&self) -> BoxFuture<'_, Result<(), Error>>;
}

struct Inner {
    backend: Box<dyn Backend>,
    default_deadline: Duration,
}

/// A running RustySplash: an engine this host manages, or a server it is
/// attached to.
///
/// The handle is a cheap clone of one shared state; clones may be used from
/// any task. [`Splash::shutdown`] stops a managed engine and removes its
/// discovery record. Dropping the last clone stops the engine and leaves
/// any remaining record stale.
#[derive(Clone)]
pub struct Splash {
    inner: Arc<Inner>,
}

impl Splash {
    /// A builder with Managed mode and a 10 minute default deadline.
    #[must_use]
    pub fn builder() -> SplashBuilder {
        SplashBuilder::new()
    }

    #[cfg_attr(
        not(any(feature = "managed", feature = "attach")),
        allow(dead_code)
    )]
    pub(crate) fn new(backend: Box<dyn Backend>, default_deadline: Duration) -> Self {
        Self {
            inner: Arc::new(Inner {
                backend,
                default_deadline,
            }),
        }
    }

    /// The mode in use. A host that asked for Managed and attached to a
    /// running server reports [`EngineMode::Attach`].
    #[must_use]
    pub fn mode(&self) -> EngineMode {
        self.inner.backend.mode()
    }

    /// The served model's id: the last two components of the model directory,
    /// such as `mlx-community/Qwen4-35B-A3B-4bit`, or what the server's
    /// discovery record names.
    #[must_use]
    pub fn model_id(&self) -> &str {
        self.inner.backend.model_id()
    }

    /// Whether the engine is ready, answered from state this handle already
    /// holds. A managed handle reads the supervisor's published state. An
    /// attached handle answers what the server last told it, at connect or at
    /// the latest [`Splash::status`].
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.inner.backend.is_ready()
    }

    /// Starts a chat request and returns its event stream. Dropping the
    /// stream cancels the request.
    ///
    /// # Errors
    ///
    /// [`Error::Unsupported`], [`Error::InvalidRequest`] and
    /// [`Error::ContextLength`] for a request that cannot be served;
    /// [`Error::NotReady`], [`Error::EngineBusy`], [`Error::EngineRecovering`], [`Error::EngineFailed`]
    /// and [`Error::Stopped`] for the engine's state; [`Error::EngineRequest`]
    /// when the engine refuses the request or the deadline expires;
    /// [`Error::Remote`] and [`Error::Io`]
    /// from an attached server.
    pub async fn chat_stream(&self, request: ChatRequest) -> Result<ChatStream, Error> {
        let default = self.inner.default_deadline;
        let budget = request
            .deadline
            .map_or(default, |requested| requested.min(default));
        let expiry = sleep(budget);
        let setup = self.inner.backend.chat_stream(request, expiry.deadline());
        before_deadline(expiry, setup).await?
    }

    /// Runs a chat request to its end and returns the whole reply.
    ///
    /// # Errors
    ///
    /// Everything [`Splash::chat_stream`] returns, and any error the stream
    /// ends with.
    pub async fn chat(&self, request: ChatRequest) -> Result<ChatOutput, Error> {
        let mut stream = self.chat_stream(request).await?;
        let mut content = String::new();
        while let Some(event) = stream.next().await {
            match event? {
                Event::Content(text) => content.push_str(&text),
                Event::Done(completion) => {
                    return Ok(ChatOutput {
                        content,
                        completion,
                    });
                }
            }
        }
        Err(Error::Stopped)
    }

    /// The engine's state. While a managed engine is ready this asks it for
    /// its status document; in every other state it answers at once.
    ///
    /// # Errors
    ///
    /// [`Error::EngineBusy`] when the control queue is full, or
    /// [`Error::Remote`] and [`Error::Io`] from an attached server.
    pub async fn status(&self) -> Result<Status, Error> {
        self.inner.backend.status().await
    }

    /// Asks a managed engine to release its weights; it loads them again for
    /// the next request.
    ///
    /// # Errors
    ///
    /// [`Error::EngineBusy`] when the control queue is full, a retryable
    /// [`Error::EngineRequest`] with code `engine_busy` while the
    /// engine holds a request, and [`Error::Unsupported`] on an attached
    /// handle, which does not own the engine.
    pub async fn release_memory(&self) -> Result<(), Error> {
        self.inner.backend.release_memory().await
    }

    /// Writes the address a server listens on into the discovery record, so
    /// that other hosts on this Mac attach to it. An unspecified address is
    /// recorded as loopback with the same port.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidRequest`] for an address loopback does not reach,
    /// [`Error::Unsupported`] on an attached handle, [`Error::Stopped`] after
    /// shutdown and [`Error::Io`] when the record cannot be written.
    pub async fn publish_address(&self, address: SocketAddr) -> Result<(), Error> {
        self.inner.backend.publish_address(address).await
    }

    /// Stops a managed engine, ends its pending requests with
    /// [`Error::Stopped`] and removes the discovery record. Every clone of the
    /// handle is stopped with it. An attached handle only marks itself not
    /// ready and the server keeps running. Use [`Self::try_shutdown`] to
    /// receive any failure to confirm teardown.
    pub async fn shutdown(&self) {
        if let Err(error) = self.try_shutdown().await {
            tracing::error!(code = error.code(), "shutdown cleanup was not confirmed");
        }
    }

    /// Shut down this handle and report whether cleanup succeeded.
    /// A cancelled wait can be retried on this handle.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Internal`] if the engine's exit or the cleanup task
    /// could not be confirmed and [`Error::Io`] if record removal failed.
    pub async fn try_shutdown(&self) -> Result<(), Error> {
        self.inner.backend.shutdown().await
    }
}

impl fmt::Debug for Splash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Splash")
            .field("mode", &self.mode())
            .field("model_id", &self.model_id())
            .field("default_deadline", &self.inner.default_deadline)
            .finish_non_exhaustive()
    }
}
