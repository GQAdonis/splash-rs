//! Per-invocation host capabilities. Nothing here travels in a client request.

use std::fmt;
use std::sync::Arc;
use std::time::Instant;

use crate::{ChatRequest, EngineMode, Error};

/// Blocking work belonging to one Managed invocation.
#[cfg(feature = "managed")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerStage {
    /// Expand documents, prepare the prompt and start the matcher.
    Prepare,
    /// Decode a batch of committed tokens and project its channels.
    Project,
    /// Close the decoder, reconcile commits and validate a natural answer.
    Finalize,
}

/// A reservation already obtained by the host before decoding input. The
/// host computes the compact retained size and owns the accounting. Release
/// capacity in the reservation's destructor, after the last worker drops it.
pub trait InputReservation: Send + Sync + 'static {
    /// Exchange upload capacity for the retained charge after preparation.
    /// This must be nonblocking and atomic with respect to other admissions.
    ///
    /// # Errors
    ///
    /// Return [`Error::EngineBusy`] if the new charge would exceed capacity.
    fn retain(&self) -> Result<(), Error>;

    /// Managed calls this once in place of [`Self::retain`]. The byte count
    /// covers every image data URL after document expansion, including one
    /// raster per PDF page. It excludes the original PDF and decoded RGB.
    /// Account for shared inputs only once. The default keeps the host's
    /// existing charge policy.
    ///
    /// # Errors
    ///
    /// Return [`Error::EngineBusy`] if the atomic exchange exceeds capacity.
    fn retain_with_image_sources(&self, _image_source_bytes: usize) -> Result<(), Error> {
        self.retain()
    }
}

/// Content-free observations scoped to one request. Use a separate observer
/// per invocation to associate these with the host's own admission record.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Observation {
    /// Setup starts under the same absolute deadline as delivery.
    Started { mode: EngineMode, deadline: Instant },
    /// Setup returned the event stream to the host.
    StreamReady,
    /// A media guard or decoder boundary on the preparation worker.
    #[cfg(feature = "managed")]
    Media(crate::MediaEvent),
    /// One disposable validation worker, including independent supervisor accounting.
    #[cfg(feature = "managed")]
    Validation(crate::ValidationEvent),
    /// The engine allocated an ID to this invocation.
    #[cfg(feature = "managed")]
    Submitted { request_id: u64 },
    /// Number of forced tokens before and after applying this row's cap.
    /// Only the frame observer establishes delivery of the capped run.
    #[cfg(feature = "managed")]
    ForcedRun { row: usize, available: usize, limit: usize, capped: usize },
    /// Projector termination and stop matching before the wire finish mapping.
    #[cfg(feature = "managed")]
    Projected {
        end: crate::GenerationEnd,
        matched_stop: bool,
        cut_in_call: bool,
        reasoning_tokens: u32,
    },
    /// Blocking work started on the worker thread.
    #[cfg(feature = "managed")]
    WorkerStarted(WorkerStage),
    /// The worker returned, including on a failed validation.
    #[cfg(feature = "managed")]
    WorkerReleased(WorkerStage),
    /// The host signalled outstanding work to stop.
    #[cfg(feature = "managed")]
    CancelRequested,
    /// All workers and engine references released the host slot.
    #[cfg(feature = "managed")]
    CapacityReleased,
}

/// Trusted in-process instrumentation for one invocation. Callbacks may race.
/// They must be bounded, nonblocking and panic-free. Compare any borrowed
/// payloads only in memory. Never log, persist or forward them.
pub trait RequestObserver: Send + Sync + 'static {
    /// Record a lifecycle or resource event.
    fn observe(&self, event: Observation);

    /// Inspect the exact template output, ordered media and sampling before
    /// dispatch. The references are sensitive and for in-memory comparison only.
    #[cfg(feature = "managed")]
    fn rendered(&self, _text: &str, _prepared: &crate::PreparedConversation) {}

    /// Inspect a decoded segment immediately before stop and channel handling.
    #[cfg(feature = "managed")]
    fn decoded(&self, _token_position: u32, _segment: &str) {}

    /// Inspect a completed structured answer immediately before validation.
    #[cfg(feature = "managed")]
    fn validation_input(&self, _answer: &str) {}

    /// Observe actual engine traffic on the owning host.
    #[cfg(feature = "managed")]
    fn frames(&self) -> Option<Arc<dyn crate::FrameObserver>> {
        None
    }

    /// Provide a one-use, bounded, nonblocking private comparison for this
    /// invocation. Never store the comparison in logs or evidence.
    #[cfg(feature = "managed")]
    fn rejections(&self) -> Option<crate::RejectionSink> {
        None
    }

    /// Arm supervision before launch. The measured callback receives the
    /// isolated matching thread's records after the worker has exited.
    #[cfg(feature = "managed")]
    fn patterns(&self) -> Option<Arc<dyn crate::PatternObserver>> {
        None
    }

    /// Provide a private target pair for observing the worker's confinement.
    #[cfg(feature = "managed")]
    fn documents(&self) -> Option<crate::DocumentWitness> {
        None
    }
}

/// Private transport comparison for the requester of one live Attach chat.
/// Use a fresh witness for each invocation, including retries and cloned
/// requests. Callbacks must be bounded, nonblocking and panic-free. Compare
/// borrowed data in memory only. Never log, persist or forward it.
#[cfg(feature = "attach")]
pub trait AttachWitness: Send + Sync + 'static {
    /// Inspect the actual response status and every Retry-After header value
    /// before Attach interprets them. An empty slice means no such header.
    fn response(&self, status: u16, retry_after: &[&[u8]]);

    /// Inspect the complete non-success body or, when `streamed` is true,
    /// the data payload of an SSE error before conversion to a typed error.
    /// Transport observation alone cannot establish delivery to the caller.
    fn error_body(&self, streamed: bool, json: &[u8]);
}

#[derive(Clone, Default)]
pub(crate) struct Hooks {
    pub(crate) observer: Option<Arc<dyn RequestObserver>>,
    pub(crate) reservation: Option<Arc<dyn InputReservation>>,
    #[cfg(feature = "attach")]
    pub(crate) attach_witness: Option<Arc<dyn AttachWitness>>,
}

impl Hooks {
    pub(crate) fn emit(&self, event: Observation) {
        if let Some(observer) = &self.observer {
            observer.observe(event);
        }
    }
}

impl fmt::Debug for Hooks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hooks").finish_non_exhaustive()
    }
}

impl PartialEq for Hooks {
    fn eq(&self, other: &Self) -> bool {
        fn same<T: ?Sized>(a: &Option<Arc<T>>, b: &Option<Arc<T>>) -> bool {
            match (a, b) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
        }
        #[cfg(feature = "attach")]
        if !same(&self.attach_witness, &other.attach_witness) {
            return false;
        }
        same(&self.observer, &other.observer) && same(&self.reservation, &other.reservation)
    }
}

impl ChatRequest {
    /// Bind a local witness to this requester's Attach response. Managed
    /// ignores it. No witness data is sent to the server or request observer.
    #[cfg(feature = "attach")]
    #[must_use]
    pub fn with_attach_witness(mut self, witness: Arc<dyn AttachWitness>) -> Self {
        self.hooks.attach_witness = Some(witness);
        self
    }

    /// Bind one trusted local observer. Attach never transmits this capability.
    #[must_use]
    pub fn with_observer(mut self, observer: Arc<dyn RequestObserver>) -> Self {
        self.hooks.observer = Some(observer);
        self
    }

    /// Keep a host's input charge alive through asynchronous preparation.
    /// Supply a fresh reservation for every invocation, including retries.
    #[must_use]
    pub fn with_input_reservation(mut self, reservation: Arc<dyn InputReservation>) -> Self {
        self.hooks.reservation = Some(reservation);
        self
    }
}
