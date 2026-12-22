//! Independent lifetimes for an HTTP response and its downstream inputs.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use splash_core::{Error, InputReservation, RequestObserver};
use tokio::task::{AbortHandle, spawn_blocking};

use crate::error::ApiError;
use crate::log::RequestId;
use crate::retained::Size;
use crate::{ApiConfig, ConnectionEvent};

/// Trusted host instrumentation. Callbacks may race and must be nonblocking,
/// bounded and panic-free. Never persist payloads seen by a core observer.
pub trait GatewayObserver: Send + Sync + 'static {
    /// Bound loopback endpoint, available before model readiness.
    fn listening(&self, _address: std::net::SocketAddr) {}

    /// Raw socket lifecycle, including requests rejected before routing.
    fn connection(&self, _event: ConnectionEvent) {}

    /// HTTP lifecycle and changes to the two admission counters.
    fn observe(&self, _event: AdmissionEvent<'_>) {}

    /// Bind an independent core observer to this HTTP request before setup.
    fn request(&self, _id: &str) -> Option<Arc<dyn RequestObserver>> {
        None
    }
}

/// A monotonic, content-free event. Each counter total belongs to the
/// specific atomic change that produced it, even under concurrent uploads.
#[derive(Clone, Copy, Debug)]
pub struct AdmissionEvent<'a> {
    /// Bare server-generated UUID, without the completion's chatcmpl- prefix.
    pub id: &'a str,
    /// Raw connection sequence when served by this crate's listener.
    pub connection: Option<u64>,
    /// Local monotonic time of the event.
    pub at: Instant,
    /// Effect observed.
    pub state: AdmissionState,
}

/// Input totals are bytes. Slot totals are outstanding generation requests.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum AdmissionState {
    /// Received an HTTP request, before checking authority.
    Received,
    /// Response selected, before delivery of its body.
    Responding { status: u16 },
    /// Reserved a generation slot before reading the body.
    Acquired { slots: usize },
    /// The entire declared length now counts against the input budget.
    Reserved { bytes: usize, total: usize },
    /// Cumulative actual bytes received for this request.
    Uploaded { bytes: usize },
    /// A file part supplied a prohibited reference before PDF preparation.
    FileReferenceRejected { message: usize, part: usize, file_id: bool, file_url: bool },
    /// Preparation exchanged the upload for its compact input charge.
    Retained { bytes: usize, total: usize },
    /// The final reader or worker dropped the input charge.
    Released { bytes: usize, total: usize },
    /// The response and any outstanding JSON reader or encoder released the slot.
    Finished { slots: usize },
}

pub(crate) struct Capacity {
    pub(crate) limit: usize,
    pub(crate) timeout: Duration,
    budget: usize,
    bytes: AtomicUsize,
    slots: AtomicUsize,
    observer: Option<Arc<dyn GatewayObserver>>,
}

impl Capacity {
    pub(crate) fn new(config: &ApiConfig, observer: Option<Arc<dyn GatewayObserver>>) -> Self {
        Self {
            limit: config.body_limit_bytes,
            timeout: config.request_timeout,
            budget: config.aggregate_limit_bytes(),
            bytes: AtomicUsize::new(0),
            slots: AtomicUsize::new(0),
            observer,
        }
    }

    pub(crate) fn emit(&self, id: &RequestId, state: AdmissionState) {
        if let Some(observer) = &self.observer {
            observer.observe(AdmissionEvent {
                id: &id.0,
                connection: id.1,
                at: Instant::now(),
                state,
            });
        }
    }

    pub(crate) fn acquire(
        self: &Arc<Self>,
        id: RequestId,
        length: usize,
    ) -> Result<(Arc<Slot>, Charge), ApiError> {
        let before = self
            .slots
            .try_update(Ordering::AcqRel, Ordering::Acquire, |slots| {
                (slots < ApiConfig::GENERATION_SLOTS).then_some(slots + 1)
            })
            .map_err(|_| overloaded())?;
        let slot = Arc::new(Slot {
            capacity: self.clone(),
            id: id.clone(),
        });
        self.emit(&id, AdmissionState::Acquired { slots: before + 1 });
        let total = self.exchange(0, length).ok_or_else(overloaded)?;
        let charge = Charge {
            capacity: self.clone(),
            id,
            charged: AtomicUsize::new(length),
            compact: Size::default(),
            retained: AtomicBool::new(false),
        };
        slot.emit(AdmissionState::Reserved { bytes: length, total });
        Ok((slot, charge))
    }

    /// Replace one charge in a single operation. Never expose a temporary
    /// credit between releasing an upload and acquiring its retained input.
    fn exchange(&self, old: usize, new: usize) -> Option<usize> {
        let replace = |used: usize| {
            used.checked_sub(old)?.checked_add(new).filter(|&sum| sum <= self.budget)
        };
        self.bytes
            .try_update(Ordering::AcqRel, Ordering::Acquire, replace)
            .ok()
            .and_then(replace)
    }
}

pub(crate) fn overloaded() -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "frontend_overloaded",
        "request capacity is exhausted, retry shortly",
    )
}

pub(crate) struct Slot {
    capacity: Arc<Capacity>,
    id: RequestId,
}

/// Disconnect aborts queued work. A worker already running owns a slot
/// reference until it returns, even after its awaiter has been dropped.
struct AbortWorker(AbortHandle);

impl Drop for AbortWorker {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl Slot {
    pub(crate) fn emit(&self, state: AdmissionState) {
        self.capacity.emit(&self.id, state);
    }

    pub(crate) fn observer(&self) -> Option<Arc<dyn RequestObserver>> {
        self.capacity.observer.as_ref()?.request(&self.id.0)
    }

    pub(crate) async fn blocking<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Self) -> Result<T, ApiError> + Send + 'static,
    ) -> Result<T, ApiError> {
        let slot = self.clone();
        let worker = spawn_blocking(move || work(&slot));
        let _guard = AbortWorker(worker.abort_handle());
        worker.await.map_err(|_| ApiError::internal())?
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let slots = self.capacity.slots.fetch_sub(1, Ordering::AcqRel) - 1;
        self.emit(AdmissionState::Finished { slots });
    }
}

pub(crate) struct Charge {
    capacity: Arc<Capacity>,
    id: RequestId,
    charged: AtomicUsize,
    compact: Size,
    retained: AtomicBool,
}

impl Charge {
    pub(crate) fn for_job(mut self, compact: Size) -> Arc<dyn InputReservation> {
        self.compact = compact;
        Arc::new(self)
    }
}

impl InputReservation for Charge {
    fn retain(&self) -> Result<(), Error> {
        self.retain_with_image_sources(self.compact.submitted_sources)
    }

    fn retain_with_image_sources(&self, image_source_bytes: usize) -> Result<(), Error> {
        // Managed supplies all image URLs after document expansion. Do not
        // also charge the submitted PDF or a second copy of inline images.
        let busy = Error::EngineBusy { retry_after_seconds: 1 };
        let Some(bytes) = self.compact.json.checked_add(image_source_bytes) else {
            return Err(busy);
        };
        if self.retained.swap(true, Ordering::AcqRel) {
            return Err(busy);
        }
        let upload = self.charged.load(Ordering::Acquire);
        let Some(total) = self.capacity.exchange(upload, bytes) else {
            self.retained.store(false, Ordering::Release);
            return Err(busy);
        };
        self.charged.store(bytes, Ordering::Release);
        self.capacity.emit(&self.id, AdmissionState::Retained { bytes, total });
        Ok(())
    }
}

impl Drop for Charge {
    fn drop(&mut self) {
        let bytes = *self.charged.get_mut();
        let total = self.capacity.bytes.fetch_sub(bytes, Ordering::AcqRel) - bytes;
        self.capacity.emit(&self.id, AdmissionState::Released { bytes, total });
    }
}
