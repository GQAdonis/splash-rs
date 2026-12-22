//! Version 20 mask responses. Counts on the wire are words, including both
//! words of each (row, token) pair. The engine negotiates tighter limits at Ready.

use std::fmt;

use crate::enums::FrameType;
use crate::error::ProtocolError;
use crate::limits::{
    MASK_RESPONSE_FIXED_BYTES, MAX_FORCED_WORDS, MAX_MASK_WORDS, MAX_SIMULATION_TOKENS,
};
use crate::wire::{Reader, frame_buffer, put_u32, put_u64, put_words};

const FRAME: FrameType = FrameType::MaskResponse;

/// One correlated answer. Neither mask bits nor forced tokens are diagnostics.
#[derive(Clone, PartialEq, Eq)]
pub struct MaskResponse {
    /// The generation request.
    pub request_id: u64,
    /// The mask request within this generation.
    pub mask_request_id: u64,
    /// Row-major, least-significant bit first.
    pub words: Vec<u32>,
    /// Ordered pairs of row index and forced token.
    pub forced: Vec<(u32, u32)>,
}

impl fmt::Debug for MaskResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MaskResponse")
            .field("request_id", &self.request_id)
            .field("mask_request_id", &self.mask_request_id)
            .field("words", &self.words.len())
            .field("forced_pairs", &self.forced.len())
            .finish()
    }
}

impl MaskResponse {
    fn validate(&self) -> Result<(), ProtocolError> {
        if self.request_id == 0 || self.mask_request_id == 0 {
            return Err(ProtocolError::InvalidRequestId { frame_type: FRAME });
        }
        if self.words.is_empty()
            || self.words.len() > MAX_MASK_WORDS as usize
            || self.forced.len() > MAX_FORCED_WORDS as usize / 2
        {
            return Err(limit());
        }
        let mut previous = 0;
        let mut count = 0;
        for &(row, _) in &self.forced {
            if row != previous {
                count = 0;
            }
            count += 1;
            if row < previous || row > MAX_SIMULATION_TOKENS || count > MAX_SIMULATION_TOKENS {
                return Err(ProtocolError::InvalidConstraint {
                    frame_type: FRAME,
                    reason: "forced rows are out of order or exceed the simulation limit",
                });
            }
            previous = row;
        }
        Ok(())
    }

    /// Writes the header, IDs, word counts, masks and forced pairs.
    ///
    /// # Errors
    ///
    /// Rejects zero IDs, invalid word counts or unordered or excessive runs.
    /// The sender must additionally enforce the current engine's row and
    /// vocabulary limits and the dimensions of the outstanding request.
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        self.validate()?;
        let word_count = self.words.len() as u32;
        let forced_count = self.forced.len() as u32 * 2;
        let size = MASK_RESPONSE_FIXED_BYTES as usize + 4 * (word_count + forced_count) as usize;
        let mut buffer = frame_buffer(FRAME, size);
        put_u64(&mut buffer, self.request_id);
        put_u64(&mut buffer, self.mask_request_id);
        put_u32(&mut buffer, word_count);
        put_u32(&mut buffer, forced_count);
        put_words(&mut buffer, &self.words);
        for &(row, token) in &self.forced {
            put_u32(&mut buffer, row);
            put_u32(&mut buffer, token);
        }
        Ok(buffer)
    }

    pub(crate) fn decode(payload: &[u8]) -> Result<Self, ProtocolError> {
        let mut reader = Reader::new(FRAME, payload);
        let request_id = reader.u64()?;
        let mask_request_id = reader.u64()?;
        let word_count = reader.u32()?;
        let forced_count = reader.u32()?;
        if word_count > MAX_MASK_WORDS || forced_count > MAX_FORCED_WORDS {
            return Err(limit());
        }
        if !forced_count.is_multiple_of(2) {
            return Err(reader.length_error("a forced token pair is incomplete"));
        }
        reader.require_remaining(
            u64::from(word_count + forced_count) * 4,
            "mask word counts do not match the payload",
        )?;
        let words = reader.words(word_count)?;
        let mut forced = Vec::with_capacity(forced_count as usize / 2);
        for _ in 0..forced_count / 2 {
            forced.push((reader.u32()?, reader.u32()?));
        }
        let response = Self { request_id, mask_request_id, words, forced };
        response.validate()?;
        Ok(response)
    }
}

fn limit() -> ProtocolError {
    ProtocolError::LimitExceeded {
        frame_type: FRAME,
        reason: "invalid mask or forced token word count",
    }
}
