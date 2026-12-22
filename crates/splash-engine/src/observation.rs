//! Borrowed observations of actual private-pipe frames.

use std::sync::Arc;
use std::time::Instant;

use splash_protocol::limits::FRAME_HEADER_BYTES;
use splash_protocol::{FrameHeader, FrameType};

use crate::masks::Delivery;
use crate::pixels::PixelBody;
use crate::request::Retention;

/// A trusted in-process observer attached to one generation. Receives the
/// payload without the header at read or after successful write. Read and
/// write callbacks can race. Compare using the supplied monotonic timestamps.
///
/// Payloads can contain prompts, token IDs, RGB pixels and masks. Inspect them only for
/// in-memory comparisons. Never persist, log or forward them. Callbacks must
/// be bounded, nonblocking and must not panic.
pub trait FrameObserver: Send + Sync + 'static {
    /// Observe a request, control, token, mask, image or terminal frame. Native error
    /// text and unrelated engine traffic are excluded.
    fn observe(&self, kind: FrameType, payload: &[u8], at: Instant);
}

pub(crate) type Observer = Option<Arc<dyn FrameObserver>>;

/// Stays with a frame until the writer completes it, even when a terminal
/// event races a Stop or Cancel and removes the original route.
pub(crate) struct Outbound {
    pub(crate) bytes: Vec<u8>,
    pub(crate) delivery: Option<Arc<Delivery>>,
    pub(crate) pixels: Option<PixelBody>,
    pub(crate) observer: Observer,
    /// A queued or partially written request or mask may outlive its route.
    pub(crate) _retention: Retention,
}

impl Outbound {
    pub(crate) fn new(bytes: Vec<u8>, observer: Observer) -> Self {
        Self { bytes, delivery: None, pixels: None, observer, _retention: None }
    }

    pub(crate) fn written(mut self, rgb: Option<&[u8]>) {
        let at = Instant::now();
        if let Some(delivery) = &self.delivery {
            delivery.written();
        }
        if let Some(pixels) = &self.pixels {
            pixels.written();
        }
        let Some(observer) = self.observer else {
            return;
        };
        // Only an explicit observer needs contiguous payloads. The writer
        // used these same two slices under one frame deadline.
        if let Some(rgb) = rgb {
            self.bytes.extend_from_slice(rgb);
        }
        if let Some((header, payload)) = self.bytes.split_first_chunk::<FRAME_HEADER_BYTES>()
            && let Ok(header) = FrameHeader::decode(header)
        {
            observer.observe(header.frame_type, payload, at);
        }
    }
}
