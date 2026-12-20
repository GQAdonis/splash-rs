//! Little-endian readers and writers shared by the encoders and decoders.

use crate::enums::FrameType;
use crate::error::ProtocolError;
use crate::limits::{FRAME_HEADER_BYTES, FRAME_MAGIC, PROTOCOL_VERSION};

const SHORT_PAYLOAD: &str = "payload is shorter than its fields";
const LONG_PAYLOAD: &str = "payload is longer than its fields";

/// Reads the fields of one payload in wire order.
pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
    frame_type: FrameType,
}

impl<'a> Reader<'a> {
    /// Starts at the first byte of `bytes`, the payload of a `frame_type` frame.
    pub(crate) fn new(frame_type: FrameType, bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            offset: 0,
            frame_type,
        }
    }

    /// An invalid-length error for this payload.
    pub(crate) fn length_error(&self, reason: &'static str) -> ProtocolError {
        ProtocolError::InvalidPayloadLength {
            frame_type: self.frame_type,
            payload_len: self.bytes.len() as u64,
            reason,
        }
    }

    /// The next `len` bytes.
    pub(crate) fn slice(&mut self, len: usize) -> Result<&'a [u8], ProtocolError> {
        let bytes = self.bytes;
        let end = self
            .offset
            .checked_add(len)
            .ok_or_else(|| self.length_error(SHORT_PAYLOAD))?;
        let slice = bytes
            .get(self.offset..end)
            .ok_or_else(|| self.length_error(SHORT_PAYLOAD))?;
        self.offset = end;
        Ok(slice)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], ProtocolError> {
        let slice = self.slice(N)?;
        let mut out = [0u8; N];
        out.copy_from_slice(slice);
        Ok(out)
    }

    pub(crate) fn u8(&mut self) -> Result<u8, ProtocolError> {
        let [value] = self.array::<1>()?;
        Ok(value)
    }

    pub(crate) fn u32(&mut self) -> Result<u32, ProtocolError> {
        Ok(u32::from_le_bytes(self.array::<4>()?))
    }

    pub(crate) fn u64(&mut self) -> Result<u64, ProtocolError> {
        Ok(u64::from_le_bytes(self.array::<8>()?))
    }

    pub(crate) fn f32(&mut self) -> Result<f32, ProtocolError> {
        Ok(f32::from_bits(self.u32()?))
    }

    /// The next `count` u32 words. Nothing is allocated unless the bytes are there.
    pub(crate) fn words(&mut self, count: u32) -> Result<Vec<u32>, ProtocolError> {
        let byte_len = (count as usize)
            .checked_mul(4)
            .ok_or_else(|| self.length_error(SHORT_PAYLOAD))?;
        let raw = self.slice(byte_len)?;
        Ok(raw
            .chunks_exact(4)
            .map(|word| u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
            .collect())
    }

    /// Bytes not yet read.
    pub(crate) fn remaining(&self) -> usize {
        self.bytes.len() - self.offset
    }

    /// Fails unless exactly `expected` bytes are left.
    pub(crate) fn require_remaining(
        &self,
        expected: u64,
        reason: &'static str,
    ) -> Result<(), ProtocolError> {
        if self.remaining() as u64 == expected {
            Ok(())
        } else {
            Err(self.length_error(reason))
        }
    }

    /// Fails unless the whole payload was read.
    pub(crate) fn finish(&self) -> Result<(), ProtocolError> {
        self.require_remaining(0, LONG_PAYLOAD)
    }
}

/// The 16 header bytes of a frame.
pub(crate) fn header_bytes(frame_type: FrameType, payload_len: u64) -> [u8; FRAME_HEADER_BYTES] {
    let mut header = [0u8; FRAME_HEADER_BYTES];
    header[..4].copy_from_slice(&FRAME_MAGIC);
    header[4..6].copy_from_slice(&PROTOCOL_VERSION.to_le_bytes());
    header[6..8].copy_from_slice(&frame_type.to_wire().to_le_bytes());
    header[8..].copy_from_slice(&payload_len.to_le_bytes());
    header
}

/// A buffer sized for a whole frame, holding its header.
pub(crate) fn frame_buffer(frame_type: FrameType, payload_len: usize) -> Vec<u8> {
    let mut buffer = Vec::with_capacity(FRAME_HEADER_BYTES + payload_len);
    buffer.extend_from_slice(&header_bytes(frame_type, payload_len as u64));
    buffer
}

pub(crate) fn put_u32(buffer: &mut Vec<u8>, value: u32) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn put_u64(buffer: &mut Vec<u8>, value: u64) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn put_f32(buffer: &mut Vec<u8>, value: f32) {
    put_u32(buffer, value.to_bits());
}

pub(crate) fn put_words(buffer: &mut Vec<u8>, words: &[u32]) {
    for word in words {
        put_u32(buffer, *word);
    }
}
