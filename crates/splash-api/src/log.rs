//! One log line per request, and the id that ties its lines together.

use std::time::Instant;

use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::HeaderValue;
use axum::http::header::CONNECTION;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

use crate::AdmissionState;
use crate::connection::Peer;
use crate::state::ApiState;

/// The id of one HTTP request: a random UUID in its simple form. A chat
/// completion's id is `chatcmpl-` followed by it.
#[derive(Clone)]
pub(crate) struct RequestId(pub(crate) String, pub(crate) Option<u64>);

impl RequestId {
    fn random(request: &Request) -> Self {
        let seq = request.extensions().get::<ConnectInfo<Peer>>().map(|peer| peer.0.seq());
        Self(Uuid::new_v4().simple().to_string(), seq)
    }
}

/// Gives the request its id and logs its method, path, status and time. The
/// registered path pattern excludes user values. No body is read here.
pub(crate) async fn log_requests(
    State(state): State<ApiState>,
    mut request: Request,
    next: Next,
) -> Response {
    let id = RequestId::random(&request);
    state.capacity.emit(&id, AdmissionState::Received);
    let method = request.method().clone();
    let path = request.extensions().get::<MatchedPath>().cloned();
    request.extensions_mut().insert(id.clone());
    let started = Instant::now();
    // Keep the correlation span available even under an error-only filter.
    let span = tracing::error_span!("request", request_id = %id.0);
    let mut response = next.run(request).instrument(span).await;
    if id.1.is_some() {
        response.headers_mut().insert(CONNECTION, HeaderValue::from_static("close"));
    }
    state.capacity.emit(&id, AdmissionState::Responding { status: response.status().as_u16() });
    tracing::info!(
        request_id = %id.0,
        method = %method,
        path = path.as_ref().map_or("unmatched", MatchedPath::as_str),
        status = response.status().as_u16(),
        elapsed_micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        "request"
    );
    response
}
