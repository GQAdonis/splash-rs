//! Only the live route retains the image set. A resume can ask for an image
//! again after losing a cached prefix, so a successful write does not evict it.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};

use splash_protocol::limits::{IMAGE_PATCH_PIXELS, MAX_IMAGE_PATCHES};
use splash_protocol::{ImagePixels, ImageSpan, PixelsRequestEvent};
use tokio::time::Instant;

use crate::error::EngineError;
use crate::observation::{Observer, Outbound};
use crate::request::Retention;

/// A full-grid image and its ordered run of merged placeholders. The caller
/// supplies the digest of the prepared image, never a client-provided key.
pub struct GenerationImage {
    /// Offset of the first placeholder token.
    pub offset: u32,
    /// Number of merged placeholders.
    pub tokens: u32,
    /// Grid height in 16-pixel patches.
    pub grid_height: u32,
    /// Grid width in 16-pixel patches.
    pub grid_width: u32,
    /// Low half of the prepared image digest.
    pub digest_lo: u64,
    /// High half of the prepared image digest.
    pub digest_hi: u64,
    /// Tight top-down RGB8, covering the entire grid.
    pub pixels: Vec<u8>,
}

impl GenerationImage {
    pub(crate) fn span(&self) -> Result<ImageSpan, EngineError> {
        let patches = u64::from(self.grid_height) * u64::from(self.grid_width);
        let patch_bytes = 3 * u64::from(IMAGE_PATCH_PIXELS).pow(2);
        if patches == 0 || patches > u64::from(MAX_IMAGE_PATCHES)
            || patches * patch_bytes != self.pixels.len() as u64
        {
            return Err(invalid_pixels());
        }
        // The Request encoder checks order, overlap, grid alignment, merged
        // token counts and the prompt boundary before anything is dispatched.
        Ok(ImageSpan {
            offset: self.offset,
            tokens: self.tokens,
            grid_height: self.grid_height,
            grid_width: self.grid_width,
            content_height: 0,
            content_width: 0,
            digest_lo: self.digest_lo,
            digest_hi: self.digest_hi,
        })
    }
}

/// Upgrading the weak reference acquires both bytes and charge in one step.
pub(crate) struct PixelSource {
    pub(crate) bytes: Vec<u8>,
    _retention: Retention,
}

/// The writer upgrades one image at a time. Queued responses cannot keep
/// a cancelled request's large buffers alive.
pub(crate) struct PixelBody {
    source: Weak<PixelSource>,
    cancelled: Arc<AtomicBool>,
    outstanding: Arc<AtomicUsize>,
    deadline: Option<Instant>,
}

impl PixelBody {
    pub(crate) fn acquire(&self) -> Option<Arc<PixelSource>> {
        if self.cancelled.load(Ordering::Acquire)
            || self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
        {
            return None;
        }
        self.source.upgrade()
    }

    pub(crate) fn written(&self) {
        self.outstanding.fetch_sub(1, Ordering::Release);
    }
}

pub(crate) struct Pixels {
    sources: Vec<Arc<PixelSource>>,
    cancelled: Arc<AtomicBool>,
    outstanding: Arc<AtomicUsize>,
    deadline: Option<Instant>,
}

impl Pixels {
    pub(crate) fn new(
        images: Vec<GenerationImage>,
        cancelled: Arc<AtomicBool>,
        deadline: Option<Instant>,
        retention: &Retention,
    ) -> Self {
        Self {
            sources: images.into_iter().map(|image| {
                Arc::new(PixelSource {
                    bytes: image.pixels,
                    _retention: retention.clone(),
                })
            }).collect(),
            cancelled,
            outstanding: Arc::new(AtomicUsize::new(0)),
            deadline,
        }
    }

    /// The decoder guarantees sorted indices, so the last one bounds them all.
    pub(crate) fn covers(&self, request: &PixelsRequestEvent) -> bool {
        request.spans.last().is_some_and(|&span| (span as usize) < self.sources.len())
    }

    /// Stage a complete pull before queueing its first span. The decoder
    /// already enforces nonempty, strictly ascending indices.
    pub(crate) fn replies(
        &self,
        request: PixelsRequestEvent,
        observer: &Observer,
    ) -> Result<Vec<Outbound>, EngineError> {
        if self.cancelled.load(Ordering::Acquire) {
            return Ok(Vec::new());
        }
        if self.outstanding.load(Ordering::Acquire) != 0 {
            return Err(invalid_pixels());
        }
        let mut replies = Vec::with_capacity(request.spans.len());
        for span in request.spans {
            let source = self.sources.get(span as usize).ok_or_else(invalid_pixels)?;
            let prefix = ImagePixels::prefix(request.request_id, span, source.bytes.len())
                .map_err(|_| invalid_pixels())?;
            let mut reply = Outbound::new(prefix, observer.clone());
            reply.pixels = Some(PixelBody {
                source: Arc::downgrade(source),
                cancelled: Arc::clone(&self.cancelled),
                outstanding: Arc::clone(&self.outstanding),
                deadline: self.deadline,
            });
            replies.push(reply);
        }
        self.outstanding.store(replies.len(), Ordering::Release);
        Ok(replies)
    }
}

impl Drop for Pixels {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

fn invalid_pixels() -> EngineError {
    EngineError::request("invalid_image_pixels", "invalid image span or RGB data", false)
}
