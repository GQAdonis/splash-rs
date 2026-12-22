//! The library's error type.

use std::path::PathBuf;

/// Back off briefly when a full engine has no more precise retry estimate.
#[cfg(any(feature = "managed", feature = "attach"))]
pub(crate) const BUSY_RETRY_SECONDS: u32 = 1;

/// Why a RustySplash operation failed.
///
/// [`Error::code`] gives a stable name for each variant. Request and remote
/// messages are private to the caller. Do not log their contents.
#[derive(Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A request field holds a value that cannot be served.
    #[error("{message}")]
    InvalidRequest {
        /// The field's name.
        field: String,
        /// What the field must be.
        message: String,
    },
    /// The request uses a field or an operation that is not served.
    #[error("{field} is not supported")]
    Unsupported {
        /// The refused field or operation.
        field: String,
    },
    /// The confined document worker could not be used safely.
    #[error("document worker unavailable")]
    DocumentUnavailable,
    /// The runtime grammar failed while producing a reply.
    #[error("output constraint failed")]
    ConstraintFailed,
    /// A natural answer violated its schema or exhausted a matching budget.
    #[error("output validation failed")]
    OutputValidationFailed,
    /// A generated invocation or event sequence could not be assembled.
    #[error("invalid model output")]
    InvalidOutput,
    /// The prompt leaves no room for output in the context window.
    #[error("the prompt is {prompt_tokens} tokens; at most {limit} fit the context window")]
    ContextLength {
        /// The prompt's token count.
        prompt_tokens: u32,
        /// The largest prompt the context window takes.
        limit: u32,
    },
    /// The pending request limit was reached. The engine did not start
    /// this request and it is safe to retry.
    #[error("the engine is busy; retry in {retry_after_seconds} s")]
    EngineBusy {
        /// Seconds to wait before retrying.
        retry_after_seconds: u32,
    },
    /// The engine failed and is being relaunched.
    #[error("the engine is recovering; retry in {retry_after_seconds} s")]
    EngineRecovering {
        /// Seconds after which a retry may succeed.
        retry_after_seconds: u32,
    },
    /// The engine failed and is no longer relaunched.
    #[error("the engine failed and is not relaunched: {reason}")]
    EngineFailed {
        /// Why relaunching stopped.
        reason: String,
    },
    /// The engine is still starting.
    #[error("the engine is not ready")]
    NotReady,
    /// The engine refused or ended this one request; it keeps serving.
    #[error("the engine refused the request with {code}")]
    EngineRequest {
        /// The engine's error code, such as `deadline_exceeded` or `engine_busy`.
        code: String,
        /// The engine's description, for the requesting client only.
        message: String,
        /// Whether a retry may succeed.
        retryable: bool,
        /// Seconds after which a retry may succeed; zero for at once.
        retry_after_seconds: u32,
    },
    /// The library could not start: a missing file, a model that cannot be
    /// served or an engine that refused to start. The message names the paths
    /// looked for.
    #[error("RustySplash could not start: {message}")]
    Start {
        /// What failed and where it was looked for.
        message: String,
    },
    /// Attach was asked for and no running server is recorded.
    #[error("no running RustySplash server is recorded at {}", .record.display())]
    NoRunningServer {
        /// The discovery record that was read.
        record: PathBuf,
    },
    /// Another process already runs an engine on this Mac and this host may
    /// not attach to it.
    #[error("process {pid} already runs an engine on this Mac")]
    EngineAlreadyRunning {
        /// The process id the discovery record names.
        pid: u32,
    },
    /// The server this host is attached to answered with an error.
    #[error("the server answered {status} {code}")]
    Remote {
        /// The HTTP status; 200 for an error sent inside a stream.
        status: u16,
        /// The server's error type, where supplied.
        kind: Option<String>,
        /// The server's error code.
        code: String,
        /// The server's description.
        message: String,
    },
    /// A file or the connection to the server failed.
    #[error("{message}")]
    Io {
        /// What failed.
        message: String,
    },
    /// The handle was shut down.
    #[error("RustySplash is stopped")]
    Stopped,
    /// The chat layer or the engine pipe failed in a way no request causes.
    #[error("internal error: {message}")]
    Internal {
        /// What failed.
        message: String,
    },
}

impl std::fmt::Debug for Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Error")
            .field("code", &self.code())
            .finish_non_exhaustive()
    }
}

impl Error {
    /// A stable snake_case name for the variant.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidRequest { .. } => "invalid_request",
            Self::Unsupported { .. } => "unsupported_field",
            Self::DocumentUnavailable => "document_unavailable",
            Self::ConstraintFailed => "constraint_error",
            Self::OutputValidationFailed => "output_validation_failed",
            Self::InvalidOutput => "model_result_invalid",
            Self::ContextLength { .. } => "context_length_exceeded",
            Self::EngineBusy { .. } => "engine_busy",
            Self::EngineRecovering { .. } => "engine_recovering",
            Self::EngineFailed { .. } => "engine_failed",
            Self::NotReady => "not_ready",
            Self::EngineRequest { .. } => "engine_request_failed",
            Self::Start { .. } => "start_failed",
            Self::NoRunningServer { .. } => "no_running_server",
            Self::EngineAlreadyRunning { .. } => "engine_already_running",
            Self::Remote { .. } => "remote_error",
            Self::Io { .. } => "io_error",
            Self::Stopped => "stopped",
            Self::Internal { .. } => "internal_error",
        }
    }
}
