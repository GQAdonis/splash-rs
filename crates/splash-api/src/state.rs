//! What the handlers share.

use splash_core::Splash;
use tokio::sync::watch;

use crate::AllowedHosts;
use crate::error::ApiError;

/// The largest request body taken unless [`ApiConfig`] says otherwise:
/// 128 MiB, the default upstream Splash documents.
pub const DEFAULT_BODY_LIMIT_BYTES: usize = 128 * 1024 * 1024;

/// How the API is served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    /// Loopback authorities accepted by every route.
    pub allowed_hosts: AllowedHosts,
    /// The largest request body taken, in bytes. A larger one is answered
    /// 413 `request_too_large`.
    pub body_limit_bytes: usize,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            allowed_hosts: AllowedHosts::default(),
            body_limit_bytes: DEFAULT_BODY_LIMIT_BYTES,
        }
    }
}

/// The router's state: the handle, once there is one.
#[derive(Clone)]
pub(crate) struct ApiState {
    splash: watch::Receiver<Option<Splash>>,
}

impl ApiState {
    pub(crate) fn new(splash: watch::Receiver<Option<Splash>>) -> Self {
        Self { splash }
    }

    /// The handle, if the engine has been started.
    pub(crate) fn started(&self) -> Option<Splash> {
        self.splash.borrow().clone()
    }

    /// The handle, or the 503 a route answers before there is one.
    pub(crate) fn splash(&self) -> Result<Splash, ApiError> {
        self.started().ok_or_else(ApiError::not_ready)
    }
}
