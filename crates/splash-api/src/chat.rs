//! `POST /v1/chat/completions`.

use std::future::pending;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::Extension;
use futures::StreamExt;
use splash_core::Splash;
use tokio::time::{Instant, timeout_at};

use crate::connection::Peer;
use crate::error::ApiError;
use crate::ingress;
use crate::log::RequestId;
use crate::response;
use crate::state::ApiState;
use crate::stream::{self, ReplyIdentity};

/// Serves one chat completion, streamed or whole.
pub(crate) async fn chat_completions(
    State(state): State<ApiState>,
    Extension(request_id): Extension<RequestId>,
    request: Request,
) -> Result<Response, ApiError> {
    let start = Instant::now();
    let outer = start.checked_add(state.capacity.timeout).ok_or_else(ApiError::internal)?;
    let length = ingress::length(request.headers(), state.capacity.limit)?;
    let peer = request.extensions().get::<ConnectInfo<Peer>>().map(|p| p.0.clone());
    let (slot, charge) = state.capacity.acquire(request_id.clone(), length)?;
    if let Some(peer) = &peer {
        // Hyper may still have writes pending after the last body poll,
        // including a refusal or timeout during upload.
        peer.hold(slot.clone(), outer);
    }
    let bytes = ingress::upload(request.into_body(), length, start, outer, &slot).await?;
    let splash = state.splash()?;
    let generate = async {
        let parser = ingress::parse(bytes, charge, &slot);
        let mut parsed = timeout_at(outer, parser).await.map_err(|_| expired())??;
        check_model(&splash, parsed.request.model.as_deref())?;
        let deadline = parsed.request.deadline
            .and_then(|timeout| start.checked_add(timeout))
            .map_or(outer, |end| end.min(outer));
        if let Some(peer) = &peer {
            peer.tighten(deadline);
        }
        if let Some(observer) = slot.observer() {
            parsed.request = parsed.request.with_observer(observer);
        }
        let identity = ReplyIdentity {
            id: format!("chatcmpl-{}", request_id.0),
            created: unix_seconds(),
            model: splash.model_id().to_owned(),
        };
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(expired());
        }
        parsed.request.deadline = Some(remaining);
        let response = if parsed.stream {
            let events = splash.chat_stream(parsed.request).await?;
            stream::respond(events, identity, parsed.include_usage)
        } else {
            response::complete(&splash, parsed.request, &identity, &slot).await?
        };
        if Instant::now() >= deadline {
            return Err(expired());
        }
        Ok(response)
    };
    // No request bytes are read here. Disconnect drops the parser awaiter
    // or the public chat future and cancels generation without replay.
    let response = tokio::select! {
        biased;
        () = disconnected(peer.as_ref()) => return Err(ApiError::invalid("client disconnected")),
        result = generate => result?,
    };
    // Retain the slot across body polls even on a host-mounted router. A
    // client can also leave while the SSE producer awaits the next token.
    Ok(response.map(|body| {
        Body::from_stream(body.into_data_stream().take_until(async move {
            let _slot = slot;
            disconnected(peer.as_ref()).await;
        }))
    }))
}

async fn disconnected(peer: Option<&Peer>) {
    match peer {
        Some(peer) => peer.disconnected().await,
        None => pending().await,
    }
}

fn expired() -> ApiError {
    ApiError::new(StatusCode::GATEWAY_TIMEOUT, "request_timeout", "request timed out")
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

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
