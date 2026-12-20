//! The frame header, the per-type payload bounds and the undecoded frame.

use std::fmt;

use bytes::Bytes;

use crate::enums::{FrameDirection, FrameType};
use crate::error::ProtocolError;
use crate::limits::{
    CORRELATION_BYTES, DONE_FIXED_BYTES, ERROR_FIXED_BYTES, FRAME_HEADER_BYTES, FRAME_MAGIC,
    GPU_SHARE_BYTES, IMAGE_PIXELS_FIXED_BYTES, MASK_REQUEST_FIXED_BYTES,
    MASK_RESPONSE_FIXED_BYTES, MAX_ERROR_STRING_BYTES, MAX_FORCED_WORDS,
    MAX_FRAME_PAYLOAD_BYTES, MAX_IMAGE_PIXEL_BYTES, MAX_IMAGE_SPANS, MAX_MASK_WORDS,
    MAX_SCORE_TOKENS, MAX_SIMULATION_TOKENS, MAX_STATUS_JSON_BYTES, MAX_TOKENS_PAYLOAD_BYTES,
    PIXELS_REQUEST_FIXED_BYTES, PROMPT_PROGRESS_BYTES, PROTOCOL_VERSION, READY_FIXED_BYTES,
    REQUEST_END_BYTES, REQUEST_FIXED_BYTES, START_BYTES, START_FAILED_FIXED_BYTES,
    STATUS_JSON_FIXED_BYTES, TOKENS_FIXED_BYTES, WARMING_BYTES,
};
use crate::wire::header_bytes;

/// The smallest and largest payload a frame type may carry, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayloadBounds {
    /// Smallest valid payload.
    pub minimum: u64,
    /// Largest valid payload.
    pub maximum: u64,
}

/// Returns the payload bounds of a frame type.
///
/// Client frame bounds are the engine's (`payloadBounds` in `Protocol.cpp`);
/// event bounds are the reference client's (`_payload_bounds` in
/// `server/protocol.py`), since the engine never decodes an event.
#[must_use]
pub const fn payload_bounds(frame_type: FrameType) -> PayloadBounds {
    let (minimum, maximum) = match frame_type {
        FrameType::Request => (REQUEST_FIXED_BYTES, MAX_FRAME_PAYLOAD_BYTES),
        FrameType::Cancel | FrameType::Stop => (REQUEST_END_BYTES, REQUEST_END_BYTES),
        FrameType::MaskResponse => (
            MASK_RESPONSE_FIXED_BYTES,
            MASK_RESPONSE_FIXED_BYTES + (MAX_MASK_WORDS as u64 + MAX_FORCED_WORDS as u64) * 4,
        ),
        FrameType::StatusRequest | FrameType::ReleaseRequest => {
            (CORRELATION_BYTES, CORRELATION_BYTES)
        }
        FrameType::GpuShare => (GPU_SHARE_BYTES, GPU_SHARE_BYTES),
        FrameType::ImagePixels => (
            IMAGE_PIXELS_FIXED_BYTES + 1,
            IMAGE_PIXELS_FIXED_BYTES + MAX_IMAGE_PIXEL_BYTES,
        ),
        FrameType::Ready => (READY_FIXED_BYTES, MAX_FRAME_PAYLOAD_BYTES),
        FrameType::Start => (START_BYTES, START_BYTES),
        FrameType::Tokens => (TOKENS_FIXED_BYTES, MAX_TOKENS_PAYLOAD_BYTES),
        FrameType::MaskRequest => (
            MASK_REQUEST_FIXED_BYTES,
            MASK_REQUEST_FIXED_BYTES + MAX_SIMULATION_TOKENS as u64 * 8,
        ),
        FrameType::Done => (
            DONE_FIXED_BYTES,
            DONE_FIXED_BYTES + MAX_SCORE_TOKENS as u64 * 4,
        ),
        FrameType::Error => (
            ERROR_FIXED_BYTES,
            ERROR_FIXED_BYTES + MAX_ERROR_STRING_BYTES * 2,
        ),
        FrameType::StatusJson => (
            STATUS_JSON_FIXED_BYTES,
            STATUS_JSON_FIXED_BYTES + MAX_STATUS_JSON_BYTES,
        ),
        FrameType::PromptProgress => (PROMPT_PROGRESS_BYTES, PROMPT_PROGRESS_BYTES),
        FrameType::StartFailed => (
            START_FAILED_FIXED_BYTES,
            START_FAILED_FIXED_BYTES + MAX_ERROR_STRING_BYTES,
        ),
        FrameType::Warming => (WARMING_BYTES, WARMING_BYTES),
        FrameType::PixelsRequest => (
            PIXELS_REQUEST_FIXED_BYTES + 4,
            PIXELS_REQUEST_FIXED_BYTES + MAX_IMAGE_SPANS as u64 * 4,
        ),
    };
    PayloadBounds {
        minimum,
        maximum: if maximum > MAX_FRAME_PAYLOAD_BYTES {
            MAX_FRAME_PAYLOAD_BYTES
        } else {
            maximum
        },
    }
}

/// Checks a payload length against the bounds of its frame type.
pub(crate) fn check_payload_len(
    frame_type: FrameType,
    payload_len: u64,
) -> Result<(), ProtocolError> {
    let bounds = payload_bounds(frame_type);
    if payload_len > bounds.maximum {
        return Err(ProtocolError::FrameTooLarge {
            frame_type,
            payload_len,
            maximum: bounds.maximum,
        });
    }
    if payload_len < bounds.minimum {
        return Err(ProtocolError::InvalidPayloadLength {
            frame_type,
            payload_len,
            reason: "payload is below the minimum for its frame type",
        });
    }
    Ok(())
}

/// A decoded frame header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    /// The frame type.
    pub frame_type: FrameType,
    /// Payload length in bytes.
    pub payload_len: u64,
}

impl FrameHeader {
    /// Writes the 16 header bytes: magic, version, frame type, payload length.
    #[must_use]
    pub fn encode(&self) -> [u8; FRAME_HEADER_BYTES] {
        header_bytes(self.frame_type, self.payload_len)
    }

    /// Reads a header of either direction and checks its payload length
    /// against the bounds of its frame type.
    ///
    /// # Errors
    ///
    /// Returns the first fault found, in this order: bad magic, unsupported
    /// version, unknown frame type, payload too large, payload too small.
    pub fn decode(bytes: &[u8; FRAME_HEADER_BYTES]) -> Result<Self, ProtocolError> {
        Self::decode_for(bytes, None)
    }

    /// As [`FrameHeader::decode`], refusing frame types of the other direction
    /// when `accepts` names one.
    pub(crate) fn decode_for(
        bytes: &[u8; FRAME_HEADER_BYTES],
        accepts: Option<FrameDirection>,
    ) -> Result<Self, ProtocolError> {
        if bytes[..4] != FRAME_MAGIC[..] {
            return Err(ProtocolError::BadMagic);
        }
        let version = u16::from_le_bytes([bytes[4], bytes[5]]);
        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion {
                found: version,
                expected: PROTOCOL_VERSION,
            });
        }
        let raw_type = u16::from_le_bytes([bytes[6], bytes[7]]);
        let frame_type = FrameType::from_wire(raw_type)
            .ok_or(ProtocolError::UnknownFrameType { raw: raw_type })?;
        if accepts.is_some_and(|direction| direction != frame_type.direction()) {
            return Err(ProtocolError::UnexpectedFrameType { frame_type });
        }
        let payload_len = u64::from_le_bytes([
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]);
        check_payload_len(frame_type, payload_len)?;
        Ok(Self {
            frame_type,
            payload_len,
        })
    }
}

/// One whole frame: its type and its undecoded payload.
///
/// `Debug` prints the payload's length, never its bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    /// The frame type.
    pub frame_type: FrameType,
    /// The payload bytes.
    pub payload: Bytes,
}

impl Frame {
    /// Builds a frame after checking the payload length against the bounds of
    /// its frame type.
    ///
    /// # Errors
    ///
    /// Returns a frame-too-large or invalid-payload-length error.
    pub fn new(frame_type: FrameType, payload: Bytes) -> Result<Self, ProtocolError> {
        check_payload_len(frame_type, payload.len() as u64)?;
        Ok(Self {
            frame_type,
            payload,
        })
    }

    /// Writes the frame as wire bytes: header, then payload.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(FRAME_HEADER_BYTES + self.payload.len());
        bytes.extend_from_slice(&header_bytes(self.frame_type, self.payload.len() as u64));
        bytes.extend_from_slice(&self.payload);
        bytes
    }
}

impl fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Frame")
            .field("frame_type", &self.frame_type)
            .field("payload_len", &self.payload.len())
            .finish()
    }
}
