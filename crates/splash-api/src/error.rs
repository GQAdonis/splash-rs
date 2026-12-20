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
        }
    }

    /// 400 for a malformed request or a bad value; `message` names the field.
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, INVALID_REQUEST, message)
    }

    /// 400 for a field this phase does not serve.
    pub(crate) fn unsupported(field: &str) -> Self {
        Self::invalid(format!("{field} is not supported"))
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

    /// The error's code.
    pub(crate) fn code(&self) -> &str {
        &self.code
    }

    /// The envelope, as a response body or a stream event carries it.
    pub(crate) fn payload(&self) -> Value {
        let kind = if self.status.is_server_error() {
            "server_error"
        } else {
            INVALID_REQUEST
        };
        json!({
            "error": {
                "message": self.message,
                "type": kind,
                "code": self.code,
            }
        })
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let unavailable = self.status == StatusCode::SERVICE_UNAVAILABLE;
        let retry_after = self
            .retry_after_seconds
            .or(unavailable.then_some(DEFAULT_RETRY_AFTER_SECONDS));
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
            Error::InvalidRequest { message, .. } => Self::invalid(message),
            Error::Unsupported { field } => Self::unsupported(&field),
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
            ),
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
            Error::EngineFailed { reason } => {
                tracing::error!(reason = %reason, "the engine failed and is not relaunched");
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
                ..
            } => engine_request(code, retryable, retry_after_seconds),
            Error::Remote {
                status,
                code,
                message,
            } => remote(status, code, message),
            other => {
                tracing::error!(
                    code = other.code(),
                    error = %other,
                    "a request failed inside the server"
                );
                Self::internal()
            }
        }
    }
}

/// An error the engine gave for one request, by the engine's code.
fn engine_request(code: String, retryable: bool, retry_after_seconds: u32) -> ApiError {
    match code.as_str() {
        "deadline_exceeded" => ApiError::new(
            StatusCode::GATEWAY_TIMEOUT,
            "request_timeout",
            "request timed out",
        ),
        "capacity_exhausted" | "kv_disk_quota" => ApiError::new(
            StatusCode::BAD_REQUEST,
            "context_length_exceeded",
            "prompt does not fit in this server's memory; shorten the conversation",
        ),
        "invalid_request" => ApiError::invalid("the engine refused the request as invalid"),
        "limit_exceeded" => ApiError::new(
            StatusCode::BAD_REQUEST,
            "limit_exceeded",
            "the request exceeds a limit of the engine",
        ),
        "model_result_invalid" => ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "model_result_invalid",
            "the model produced an invalid result for this request",
        ),
        "engine_busy" => ApiError::new(
            StatusCode::CONFLICT,
            "engine_busy",
            "the engine is serving a request; retry when it is idle",
        ),
        _ if retryable => ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            code,
            "the engine could not serve the request now; retry",
        )
        .retry_after(retry_after_seconds.max(DEFAULT_RETRY_AFTER_SECONDS)),
        _ => {
            tracing::error!(engine_code = %code, "the engine failed a request");
            ApiError::internal()
        }
    }
}

/// An error a server this handle is attached to answered, passed through. An
/// error sent inside a stream arrives with status 200 and is answered 502.
fn remote(status: u16, code: String, message: String) -> ApiError {
    let status = StatusCode::from_u16(status)
        .ok()
        .filter(|status| status.is_client_error() || status.is_server_error())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    ApiError::new(status, code, message)
}
