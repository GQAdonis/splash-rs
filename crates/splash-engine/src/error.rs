//! The supervisor's error type.

use splash_protocol::StartFailureKind;

/// Why an engine operation failed.
///
/// Request messages belong only to the requesting client. Both diagnostic
/// formats omit them because the engine may quote input in its explanation.
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
pub enum EngineError {
    /// The engine process could not be started.
    #[error("the engine process could not be started: {message}")]
    Spawn {
        /// The operating system's reason.
        message: String,
    },
    /// The engine answered its start with StartFailed.
    #[error("the engine refused to start ({kind:?})")]
    StartFailed {
        /// Why the start failed.
        kind: StartFailureKind,
        /// Whether every relaunch would meet the same failure.
        permanent: bool,
    },
    /// The engine did not send Ready in time.
    #[error("the engine was not ready within {seconds} s")]
    ReadyTimeout {
        /// The timeout that passed, in seconds.
        seconds: u64,
    },
    /// The supervisor refused a new generation before sending it. Retry once
    /// another request finishes or the outbound buffer drains.
    #[error("the engine is busy")]
    Busy,
    /// The engine failed and is being relaunched.
    #[error("the engine is recovering; retry in {retry_after_seconds} s")]
    Recovering {
        /// Seconds after which a retry may succeed; 1 to 59.
        retry_after_seconds: u32,
    },
    /// The engine failed and is no longer relaunched.
    #[error("the engine failed and is not relaunched: {reason}")]
    Failed {
        /// Why relaunching stopped.
        reason: String,
    },
    /// This one request failed; the engine keeps serving.
    #[error("the request failed with {code}")]
    Request {
        /// The engine's error code, such as `deadline_exceeded`, or the
        /// protocol issue code of a request this side refused to encode.
        code: String,
        /// The description that came with the code.
        message: String,
        /// Whether a retry may succeed.
        retryable: bool,
        /// Seconds after which a retry may succeed; zero for at once.
        retry_after_seconds: u32,
        /// The prompt tokens that would fit; zero where the engine cannot say.
        fits_tokens: u32,
    },
    /// The engine's output broke the protocol.
    #[error("the engine broke the protocol: {message}")]
    Protocol {
        /// Which rule was broken.
        message: String,
    },
    /// The supervisor was shut down.
    #[error("the engine supervisor is stopped")]
    Stopped,
    /// A pipe to the engine failed.
    #[error("engine I/O failed: {message}")]
    Io {
        /// What failed.
        message: String,
    },
}

impl std::fmt::Debug for EngineError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, formatter)
    }
}

impl EngineError {
    /// A request error raised on this side, not by the engine.
    pub(crate) fn request(code: &str, message: impl Into<String>, retryable: bool) -> Self {
        Self::Request {
            code: code.to_owned(),
            message: message.into(),
            retryable,
            retry_after_seconds: 0,
            fits_tokens: 0,
        }
    }
}
