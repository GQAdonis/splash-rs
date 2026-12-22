//! The OpenAI error envelope and the mapping from library errors to it.

use std::borrow::Cow;

use axum::Json;
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use splash_core::Error;

/// The code of a malformed request or a field that cannot be honoured.
const INVALID_REQUEST: &str = "invalid_request_error";
/// The seconds a 503 invites the client to wait where nothing says more.
const DEFAULT_RETRY_AFTER_SECONDS: u32 = 1;
/// The longest wait a recovering engine may ask for; the JavaScript OpenAI
/// SDK follows no longer one.
const MAX_RECOVERY_RETRY_SECONDS: u32 = 59;

/// An error as the API answers it.
pub(crate) struct ApiError {
    status: StatusCode,
    code: Cow<'static, str>,
    message: String,
    retry_after_seconds: Option<u32>,
    detail: Detail,
}

/// Machine-readable information for hosts using Attach, including SSE errors.
enum Detail {
    None,
    RemoteKind(String),
    Field(String),
    Context { prompt_tokens: u32, limit: u32 },
    Engine { code: String, retryable: bool },
}

impl ApiError {
    pub(crate) fn new(
        status: StatusCode,
        code: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            retry_after_seconds: None,
            detail: Detail::None,
        }
    }

    /// 400 for a malformed request or a bad value; `message` names the field.
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, INVALID_REQUEST, message)
    }

    /// A typed field error survives the round trip through Attach.
    pub(crate) fn invalid_field(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self::invalid(message).with_detail(Detail::Field(field.into()))
    }

    /// 400 for a field this phase does not serve.
    pub(crate) fn unsupported(field: &str) -> Self {
        Self::new(
            StatusCode::BAD_REQUEST,
            "unsupported_field",
            format!("{field} is not supported"),
        )
        .with_detail(Detail::Field(field.to_owned()))
    }

    /// 404 for a path, or a method on a path, that nothing serves.
    pub(crate) fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", "not found")
    }

    /// 404 for a model name the server does not answer to.
    pub(crate) fn model_not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "model_not_found", message)
    }

    /// 503 while the engine has not finished starting.
    pub(crate) fn not_ready() -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            "the engine is not ready",
        )
    }

    /// 500 with nothing about the cause.
    pub(crate) fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_server_error",
            "internal server error",
        )
    }

    fn retry_after(mut self, seconds: u32) -> Self {
        self.retry_after_seconds = Some(seconds);
        self
    }

    fn with_detail(mut self, detail: Detail) -> Self {
        self.detail = detail;
        self
    }

    fn retry_delay(&self) -> Option<u32> {
        self.retry_after_seconds.or_else(|| {
            (self.status == StatusCode::SERVICE_UNAVAILABLE).then_some(DEFAULT_RETRY_AFTER_SECONDS)
        })
    }

    /// The envelope, as a response body or a stream event carries it.
    pub(crate) fn payload(&self) -> Value {
        let kind = if self.status.is_server_error() {
            "server_error"
        } else {
            INVALID_REQUEST
        };
        let mut error = serde_json::Map::new();
        error.insert("message".into(), json!(self.message));
        error.insert("type".into(), json!(kind));
        error.insert("code".into(), json!(self.code));
        if let Some(seconds) = self.retry_delay() {
            error.insert("retry_after_seconds".into(), json!(seconds));
        }
        match &self.detail {
            Detail::None => {}
            Detail::RemoteKind(kind) => {
                error.insert("type".into(), json!(kind));
            }
            Detail::Field(field) => {
                error.insert("param".into(), json!(field));
            }
            Detail::Context { prompt_tokens, limit } => {
                error.insert("prompt_tokens".into(), json!(prompt_tokens));
                error.insert("limit".into(), json!(limit));
            }
            Detail::Engine { code, retryable } => {
                error.insert("engine_code".into(), json!(code));
                error.insert("retryable".into(), json!(retryable));
            }
        }
        json!({ "error": error })
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let retry_after = self.retry_delay();
        let mut response = (self.status, Json(self.payload())).into_response();
        if let Some(seconds) = retry_after {
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

impl From<Error> for ApiError {
    fn from(error: Error) -> Self {
        match error {
            Error::InvalidRequest { field, message } => {
                Self::invalid_field(field, message)
            }
            Error::Unsupported { field } => Self::unsupported(&field),
            Error::DocumentUnavailable => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "document_unavailable",
                "document worker unavailable",
            ),
            Error::ConstraintFailed => Self::new(
                StatusCode::BAD_REQUEST,
                "constraint_error",
                "output constraint failed",
            ),
            Error::OutputValidationFailed => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "output_validation_failed",
                "output validation failed",
            ),
            Error::InvalidOutput => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "model_result_invalid",
                "invalid model output",
            ),
            Error::ContextLength {
                prompt_tokens,
                limit,
            } => Self::new(
                StatusCode::BAD_REQUEST,
                "context_length_exceeded",
                format!(
                    "prompt exceeds the context window: {prompt_tokens} tokens > {limit} \
                     maximum input tokens"
                ),
            )
            .with_detail(Detail::Context { prompt_tokens, limit }),
            Error::EngineBusy {
                retry_after_seconds,
            } => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "frontend_overloaded",
                "request queue is full",
            )
            .retry_after(retry_after_seconds.max(DEFAULT_RETRY_AFTER_SECONDS)),
            Error::EngineRecovering {
                retry_after_seconds,
            } => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "engine_recovering",
                "engine is recovering; retry shortly",
            )
            .retry_after(retry_after_seconds.clamp(1, MAX_RECOVERY_RETRY_SECONDS)),
            Error::EngineFailed { .. } => {
                tracing::error!("the engine failed and is not relaunched");
                Self::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "engine_failed",
                    "the engine failed and is not restarted",
                )
            }
            Error::NotReady => Self::not_ready(),
            Error::Stopped => Self::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "server_shutdown",
                "the server is shutting down",
            ),
            Error::EngineRequest {
                code,
                retryable,
                retry_after_seconds,
                message,
            } => engine_request(code, message, retryable, retry_after_seconds),
            Error::Remote {
                status,
                kind,
                code,
                message,
            } => remote(status, kind, code, message),
            other => {
                tracing::error!(
                    code = other.code(),
                    "a request failed inside the server"
                );
                Self::internal()
            }
        }
    }
}

/// An error the engine gave for one request, by the engine's code.
fn engine_request(
    code: String,
    message: String,
    retryable: bool,
    retry_after_seconds: u32,
) -> ApiError {
    let status = match code.as_str() {
        "deadline_exceeded" => StatusCode::GATEWAY_TIMEOUT,
        // A memory-release command during generation is a state conflict.
        // Chat admission uses the distinct EngineBusy variant above.
        "engine_busy" => StatusCode::CONFLICT,
        _ if retryable => StatusCode::SERVICE_UNAVAILABLE,
        "invalid_constraint" | "invalid_count" | "invalid_deadline" | "invalid_enum_value"
        | "invalid_request" | "invalid_sampling" | "limit_exceeded" => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let wire_code = if code == "deadline_exceeded" { "request_timeout" } else { code.as_str() };
    // Only the response to this request receives engine-authored text.
    let error = ApiError::new(status, wire_code.to_owned(), message)
        .with_detail(Detail::Engine { code, retryable });
    if retryable {
        error.retry_after(retry_after_seconds)
    } else {
        error
    }
}

/// An error a server this handle is attached to answered, passed through. An
/// error sent inside a stream arrives with status 200 and is answered 502.
fn remote(status: u16, kind: Option<String>, code: String, message: String) -> ApiError {
    let status = StatusCode::from_u16(status)
        .ok()
        .filter(|status| status.is_client_error() || status.is_server_error())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let error = ApiError::new(status, code, message);
    match kind {
        Some(kind) => error.with_detail(Detail::RemoteKind(kind)),
        None => error,
    }
}
