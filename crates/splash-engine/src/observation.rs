//! Borrowed observations of actual private-pipe frames.

use std::sync::Arc;
use std::time::Instant;

use splash_protocol::limits::FRAME_HEADER_BYTES;
use splash_protocol::{FrameHeader, FrameType};

use crate::masks::Delivery;

/// A trusted in-process observer attached to one generation. Receives the
/// payload without the header at read or after successful write. Read and
/// write callbacks can race. Compare using the supplied monotonic timestamps.
///
/// Payloads can contain prompts, token IDs and masks. Inspect them only for
/// in-memory comparisons. Never persist, log or forward them. Callbacks must
/// be bounded, nonblocking and must not panic.
pub trait FrameObserver: Send + Sync + 'static {
    /// Observe a request, control, token, mask or terminal frame. Native error
    /// text and unrelated engine traffic are excluded.
    fn observe(&self, kind: FrameType, payload: &[u8], at: Instant);
}

pub(crate) type Observer = Option<Arc<dyn FrameObserver>>;

/// Stays with a frame until the writer completes it, even when a terminal
/// event races a Stop or Cancel and removes the original route.
pub(crate) struct Outbound {
    pub(crate) bytes: Vec<u8>,
    pub(crate) delivery: Option<Arc<Delivery>>,
    pub(crate) observer: Observer,
}

impl Outbound {
    pub(crate) fn new(bytes: Vec<u8>, observer: Observer) -> Self {
        Self { bytes, delivery: None, observer }
    }

    pub(crate) fn written(&self) {
        if let Some(delivery) = &self.delivery {
            delivery.written();
        }
        if let Some(observer) = &self.observer
            && let Some((header, payload)) = self.bytes.split_first_chunk::<FRAME_HEADER_BYTES>()
            && let Ok(header) = FrameHeader::decode(header)
        {
            observer.observe(header.frame_type, payload, Instant::now());
        }
    }
}
