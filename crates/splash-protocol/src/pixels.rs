//! One version 20 ImagePixels frame carries one span's RGB bytes.

use std::fmt;

use crate::enums::FrameType;
use crate::error::ProtocolError;
use crate::header::check_payload_len;
use crate::limits::{FRAME_HEADER_BYTES, IMAGE_PIXELS_FIXED_BYTES, MAX_IMAGE_SPANS};
use crate::wire::{Reader, header_bytes, put_u32, put_u64};

const FRAME: FrameType = FrameType::ImagePixels;

/// Pixels of a single requested image in top-down RGB8 order.
#[derive(Clone, PartialEq, Eq)]
pub struct ImagePixels {
    /// Nonzero generation request ID.
    pub request_id: u64,
    /// Zero-based index into the request's ordered image spans.
    pub span: u32,
    /// Full patch grid. Its dimensions are carried by the Request frame.
    pub pixels: Vec<u8>,
}

impl fmt::Debug for ImagePixels {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ImagePixels")
            .field("request_id", &self.request_id)
            .field("span", &self.span)
            .field("pixel_bytes", &self.pixels.len())
            .finish()
    }
}

impl ImagePixels {
    /// Encode just the header and identity fields so the pipe writer can
    /// append the original RGB buffer directly, without copying the image.
    ///
    /// # Errors
    ///
    /// Rejects zero IDs, impossible span indices and lengths outside the
    /// frame limits. The route checks the exact length against the span.
    pub fn prefix(request_id: u64, span: u32, length: usize) -> Result<Vec<u8>, ProtocolError> {
        validate_identity(request_id, span)?;
        let size = IMAGE_PIXELS_FIXED_BYTES.saturating_add(length as u64);
        check_payload_len(FRAME, size)?;
        let mut bytes = Vec::with_capacity(FRAME_HEADER_BYTES + IMAGE_PIXELS_FIXED_BYTES as usize);
        bytes.extend_from_slice(&header_bytes(FRAME, size));
        put_u64(&mut bytes, request_id);
        put_u32(&mut bytes, span);
        Ok(bytes)
    }

    /// Encode one complete frame including the RGB bytes.
    ///
    /// # Errors
    ///
    /// Returns the identity and length errors of [`Self::prefix`].
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        let mut bytes = Self::prefix(self.request_id, self.span, self.pixels.len())?;
        bytes.extend_from_slice(&self.pixels);
        Ok(bytes)
    }

    pub(crate) fn decode(payload: &[u8]) -> Result<Self, ProtocolError> {
        check_payload_len(FRAME, payload.len() as u64)?;
        let mut reader = Reader::new(FRAME, payload);
        let request_id = reader.u64()?;
        let span = reader.u32()?;
        validate_identity(request_id, span)?;
        let pixels = reader.slice(reader.remaining())?.to_vec();
        Ok(Self { request_id, span, pixels })
    }
}

fn validate_identity(request_id: u64, span: u32) -> Result<(), ProtocolError> {
    if request_id == 0 {
        return Err(ProtocolError::InvalidRequestId { frame_type: FRAME });
    }
    if span >= MAX_IMAGE_SPANS {
        return Err(ProtocolError::InvalidCount {
            frame_type: FRAME,
            reason: "image span index exceeds the request limit",
        });
    }
    Ok(())
}
