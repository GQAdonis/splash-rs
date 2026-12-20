//! One log line per request, and the id that ties its lines together.

use std::time::Instant;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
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
/// path is logged without its query, and no body is read here.
pub(crate) async fn log_requests(mut request: Request, next: Next) -> Response {
    let id = RequestId::random();
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    request.extensions_mut().insert(id.clone());
    let started = Instant::now();
    let response = next.run(request).await;
    tracing::info!(
        request_id = %id.0,
        method = %method,
        path = %path,
        status = response.status().as_u16(),
        elapsed_micros = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        "request"
    );
    response
}
