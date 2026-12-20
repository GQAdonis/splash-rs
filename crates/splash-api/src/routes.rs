//! The routes beside chat completions.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::http::header::RETRY_AFTER;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use splash_core::{Splash, Status};

use crate::error::ApiError;
use crate::state::ApiState;

/// `GET /health`: 200 while the process answers.
pub(crate) async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

/// `GET /ready`: 200 only while the engine is ready.
pub(crate) async fn ready(State(state): State<ApiState>) -> Response {
    if state.started().is_some_and(|splash| splash.is_ready()) {
        Json(json!({"status": "ready"})).into_response()
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            [(RETRY_AFTER, "1")],
            Json(json!({"status": "unavailable"})),
        )
            .into_response()
    }
}

/// `GET /status`: the library's typed status as JSON.
pub(crate) async fn status(State(state): State<ApiState>) -> Result<Json<Status>, ApiError> {
    let splash = state.splash()?;
    Ok(Json(splash.status().await?))
}

/// The served model as `/v1/models` describes it.
async fn model_object(splash: &Splash) -> Result<Value, ApiError> {
    let status = splash.status().await?;
    Ok(json!({
        "id": splash.model_id(),
        "object": "model",
        "created": 0,
        "owned_by": "splash",
        "max_model_len": status.max_context_tokens,
        "context_length": status.max_context_tokens,
    }))
}

/// `GET /v1/models`: the one served model.
pub(crate) async fn list_models(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let splash = state.splash()?;
    let model = model_object(&splash).await?;
    Ok(Json(json!({"object": "list", "data": [model]})))
}

/// `GET /v1/models/{id}`: the served model, whose id holds a `/`.
pub(crate) async fn get_model(
    State(state): State<ApiState>,
    Path(id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    let splash = state.splash()?;
    if id != splash.model_id() {
        return Err(ApiError::model_not_found("model not found"));
    }
    Ok(Json(model_object(&splash).await?))
}

/// `POST /v1/memory/release`: asks the engine to give its weights back. The
/// request body is not read.
pub(crate) async fn release_memory(State(state): State<ApiState>) -> Result<Json<Value>, ApiError> {
    let splash = state.splash()?;
    splash.release_memory().await?;
    Ok(Json(json!({"released": true})))
}

/// Every path, and every method on a served path, that no route takes.
pub(crate) async fn not_found() -> ApiError {
    ApiError::not_found()
}
