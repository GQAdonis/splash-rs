//! `POST /v1/chat/completions`.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde_json::json;
use splash_core::{ChatRequest, FinishReason, Splash};

use crate::error::ApiError;
use crate::log::RequestId;
use crate::request::ChatBody;
use crate::state::ApiState;
use crate::stream::{self, ReplyIdentity};

/// Serves one chat completion, streamed or whole.
pub(crate) async fn chat_completions(
    State(state): State<ApiState>,
    Extension(request_id): Extension<RequestId>,
    body: Result<Json<ChatBody>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(body) = body.map_err(|rejection| body_error(&rejection))?;
    let parsed = body.parse()?;
    let splash = state.splash()?;
    check_model(&splash, parsed.request.model.as_deref())?;
    let identity = ReplyIdentity {
        id: format!("chatcmpl-{}", request_id.0),
        created: unix_seconds(),
        model: splash.model_id().to_owned(),
    };
    if parsed.stream {
        let events = splash.chat_stream(parsed.request).await?;
        Ok(stream::respond(events, identity, parsed.include_usage))
    } else {
        complete(&splash, parsed.request, &identity).await
    }
}

/// Why the body could not be read, in the API's own shape.
fn body_error(rejection: &JsonRejection) -> ApiError {
    let status = rejection.status();
    if status == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::new(status, "request_too_large", "the request body is too large")
    } else if status == StatusCode::UNSUPPORTED_MEDIA_TYPE {
        ApiError::new(
            status,
            "invalid_request_error",
            "Content-Type must be application/json",
        )
    } else if matches!(rejection, JsonRejection::JsonDataError(_)) {
        ApiError::invalid("the request body must be a JSON object")
    } else {
        ApiError::invalid("invalid JSON request body")
    }
}

/// Refuses a model name that is not the served one, as upstream does. An
/// absent or empty name means the served model.
fn check_model(splash: &Splash, requested: Option<&str>) -> Result<(), ApiError> {
    match requested {
        Some(name) if name != splash.model_id() => {
            Err(ApiError::model_not_found(format!("model {name} not found")))
        }
        _ => Ok(()),
    }
}

/// Runs the request to its end and answers one `chat.completion` object.
/// Dropping this future, as the server does when the client goes away, drops
/// the library's stream and so cancels the request.
async fn complete(
    splash: &Splash,
    request: ChatRequest,
    identity: &ReplyIdentity,
) -> Result<Response, ApiError> {
    let output = splash.chat(request).await?;
    let completion = output.completion;
    if completion.finish_reason == FinishReason::Cancelled {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "request_cancelled",
            "the request was cancelled before it finished",
        ));
    }
    tracing::info!(
        completion_id = %identity.id,
        stream = false,
        finish_reason = completion.finish_reason.as_str(),
        prompt_tokens = completion.usage.prompt_tokens,
        completion_tokens = completion.usage.completion_tokens,
        prefill_micros = completion.timings.prefill_micros,
        decode_micros = completion.timings.decode_micros,
        wall_micros = completion.timings.wall_micros,
        "chat completion finished"
    );
    let body = json!({
        "id": identity.id,
        "object": "chat.completion",
        "created": identity.created,
        "model": identity.model,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": output.content},
            "finish_reason": completion.finish_reason.as_str(),
        }],
        "usage": stream::usage_json(completion.usage),
        "timings": completion.timings,
    });
    Ok(Json(body).into_response())
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
