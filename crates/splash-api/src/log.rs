//! One log line per request, and the id that ties its lines together.

use std::time::Instant;

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

/// The id of one HTTP request: a random UUID in its simple form. A chat
/// completion's id is `chatcmpl-` followed by it.
#[derive(Clone)]
pub(crate) struct RequestId(pub(crate) String);

impl RequestId {
    fn random() -> Self {
        Self(Uuid::new_v4().simple().to_string())
    }
}

/// Gives the request its id and logs its method, path, status and time. The
/// registered path pattern excludes user values. No body is read here.
pub(crate) async fn log_requests(mut request: Request, next: Next) -> Response {
    let id = RequestId::random();
    let method = request.method().clone();
    let path = request.extensions().get::<MatchedPath>().cloned();
    request.extensions_mut().insert(id.clone());
    let started = Instant::now();
    // Keep the correlation span available even under an error-only filter.
    let span = tracing::error_span!("request", request_id = %id.0);
    let response = next.run(request).instrument(span).await;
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
