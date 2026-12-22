//! HTTP API over `splash-core`.
//!
//! [`router`] builds the Axum router a server, or a host application, mounts:
//! OpenAI Chat Completions, the model list, health, readiness, status and the
//! explicit memory release. Every handler uses the public `splash-core` API
//! and nothing below it.
//!
//! # Content
//!
//! Request and response bodies are never logged. Log lines carry the method,
//! the path, the status, a request id, token counts and timings.
//!
//! # Errors
//!
//! Every error is answered as `{"error": {"message", "type", "code"}}`, with
//! `type` `server_error` for a 5xx status and `invalid_request_error`
//! otherwise, as upstream Splash documents it.

mod admission;
mod authority;
mod chat;
mod connection;
mod error;
mod ingress;
mod log;
mod request;
mod response;
mod retained;
mod routes;
mod state;
mod stream;

use std::future::Future;
use std::io;
use std::sync::Arc;

use axum::Router;
use axum::middleware;
use axum::routing::{get, post};
use splash_core::Splash;
use tokio::net::TcpListener;
use tokio::sync::watch;

pub use admission::{AdmissionEvent, AdmissionState, GatewayObserver};
pub use authority::AllowedHosts;
pub use connection::{ConnectionEvent, ConnectionState};
pub use state::{ApiConfig, DEFAULT_BODY_LIMIT_BYTES, DEFAULT_REQUEST_TIMEOUT};

use connection::{GatewayListener, Peer};
use state::ApiState;

/// Serve the API on the caller's bound loopback listener. When `shutdown`
/// resolves, stop accepting connections and drain in-flight requests.
///
/// # Errors
///
/// Returns the HTTP server's I/O error if serving fails.
pub async fn serve(
    listener: TcpListener,
    splash: watch::Receiver<Option<Splash>>,
    config: ApiConfig,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    run(listener, splash, config, None, shutdown).await
}

/// Serve with trusted local lifecycle and per-request instrumentation.
/// The observer has no HTTP representation or client-controlled switch.
///
/// # Errors
///
/// Like [`serve`], rejects non-loopback listeners and propagates I/O errors.
pub async fn serve_observed(
    listener: TcpListener,
    splash: watch::Receiver<Option<Splash>>,
    config: ApiConfig,
    observer: Arc<dyn GatewayObserver>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    run(listener, splash, config, Some(observer), shutdown).await
}

async fn run(
    listener: TcpListener,
    splash: watch::Receiver<Option<Splash>>,
    config: ApiConfig,
    observer: Option<Arc<dyn GatewayObserver>>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()> {
    let address = listener.local_addr()?;
    if !address.ip().is_loopback() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "loopback listener required"));
    }
    if let Some(observer) = &observer {
        observer.listening(address);
    }
    let listener = GatewayListener::new(listener, observer.clone(), config.body_limit_bytes);
    let app = routes(splash, config, observer).into_make_service_with_connect_info::<Peer>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}

/// The API over a running `splash`, with the default [`ApiConfig`].
pub fn router(splash: Splash) -> Router {
    // The receiver keeps the last value after its sender is dropped.
    let (_sender, receiver) = watch::channel(Some(splash));
    router_with_state(receiver, ApiConfig::default())
}

/// The API over a `Splash` that may not exist yet.
///
/// While the channel holds `None`, `GET /health` answers 200, `GET /ready`
/// answers 503 and every other route answers 503 `not_ready`. Once a handle
/// is sent, every route serves it. A server uses this to listen before its
/// engine has loaded.
///
/// When mounting this router the host owns the socket limits, raw framing
/// checks before HTTP header normalization and final write deadlines. Use
/// [`serve`] to include those protections on the loopback listener.
pub fn router_with_state(splash: watch::Receiver<Option<Splash>>, config: ApiConfig) -> Router {
    routes(splash, config, None)
}

fn routes(
    splash: watch::Receiver<Option<Splash>>,
    config: ApiConfig,
    observer: Option<Arc<dyn GatewayObserver>>,
) -> Router {
    let state = ApiState::new(splash, &config, observer);
    Router::new()
        .route("/v1/chat/completions", post(chat::chat_completions))
        .route("/v1/models", get(routes::list_models))
        .route("/v1/models/{*id}", get(routes::get_model))
        .route("/v1/memory/release", post(routes::release_memory))
        .route("/health", get(routes::health))
        .route("/ready", get(routes::ready))
        .route("/status", get(routes::status))
        .fallback(routes::not_found)
        .method_not_allowed_fallback(routes::not_found)
        .layer(middleware::from_fn_with_state(
            config.allowed_hosts,
            authority::require_loopback,
        ))
        .layer(middleware::from_fn_with_state(state.clone(), log::log_requests))
        .with_state(state)
}
