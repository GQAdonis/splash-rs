//! What the handlers share.

use std::sync::Arc;
use std::time::Duration;

use splash_core::Splash;
use tokio::sync::watch;

use crate::admission::Capacity;
use crate::error::ApiError;
use crate::{AllowedHosts, GatewayObserver};

/// Maximum request size, including inline documents and images.
pub const DEFAULT_BODY_LIMIT_BYTES: usize = 128 * 1024 * 1024;

/// The same ten-minute ceiling as the default Managed host.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(600);

/// How the API is served.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiConfig {
    /// Loopback authorities accepted by every route.
    pub allowed_hosts: AllowedHosts,
    /// The largest request body taken, in bytes. A larger one is answered
    /// 413 `request_too_large`.
    pub body_limit_bytes: usize,
    /// Total time allowed from upload through generation.
    pub request_timeout: Duration,
}

impl ApiConfig {
    /// Requests admitted from upload through response delivery.
    pub const GENERATION_SLOTS: usize = 32;
    /// Includes capacity for control traffic during generation saturation.
    pub const CONNECTION_SLOTS: usize = Self::GENERATION_SLOTS + 64;
    /// Maximum idle time during a transfer.
    pub const IO_IDLE: Duration = Duration::from_secs(30);
    /// Rate used to add transfer time to the initial upload allowance.
    pub const UPLOAD_BYTES_PER_SECOND: u32 = 512 * 1024;

    /// Shared budget for uploads, parsing and retained generation inputs.
    #[must_use]
    pub fn aggregate_limit_bytes(&self) -> usize {
        (512 * 1024 * 1024).max(self.body_limit_bytes.saturating_mul(2))
    }
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            allowed_hosts: AllowedHosts::default(),
            body_limit_bytes: DEFAULT_BODY_LIMIT_BYTES,
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
        }
    }
}

/// The router's state: the handle, once there is one.
#[derive(Clone)]
pub(crate) struct ApiState {
    splash: watch::Receiver<Option<Splash>>,
    pub(crate) capacity: Arc<Capacity>,
}

impl ApiState {
    pub(crate) fn new(
        splash: watch::Receiver<Option<Splash>>,
        config: &ApiConfig,
        observer: Option<Arc<dyn GatewayObserver>>,
    ) -> Self {
        Self {
            splash,
            capacity: Arc::new(Capacity::new(config, observer)),
        }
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
