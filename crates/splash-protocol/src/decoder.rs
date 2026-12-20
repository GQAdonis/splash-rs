//! The incremental frame decoder.

use std::fmt;

use bytes::BytesMut;

use crate::enums::FrameDirection;
use crate::error::ProtocolError;
use crate::event::Event;
use crate::header::{Frame, FrameHeader};
use crate::limits::{FRAME_HEADER_BYTES, MAX_FRAME_PAYLOAD_BYTES};

/// Turns a byte stream, split at any boundary, into whole frames.
///
/// Feed it chunks as they arrive, then pull frames until it returns
/// `Ok(None)`. The frames it yields do not depend on how the input was split.
///
/// A header is checked as soon as its 16 bytes are there: magic, version,
/// frame type, direction, and the payload length against the bounds of its
/// frame type. Memory for a payload is reserved only after that check, so a
/// header that declares an oversized payload costs nothing.
///
/// After any error the decoder is finished: framing can no longer be trusted,
/// further input is dropped and every later call returns the same error.
///
/// `Debug` prints the number of buffered bytes, never the bytes.
pub struct FrameDecoder {
    buffer: BytesMut,
    accepts: FrameDirection,
    failure: Option<ProtocolError>,
}

impl FrameDecoder {
    /// A decoder for the engine's output: it accepts engine events only.
    #[must_use]
    pub fn for_engine_events() -> Self {
        Self::accepting(FrameDirection::EngineToClient)
    }

    /// A decoder for the engine's input: it accepts client frames only.
    #[must_use]
    pub fn for_client_frames() -> Self {
        Self::accepting(FrameDirection::ClientToEngine)
    }

    fn accepting(accepts: FrameDirection) -> Self {
        Self {
            buffer: BytesMut::new(),
            accepts,
            failure: None,
        }
    }

    /// Appends bytes read from the stream. Call [`FrameDecoder::next_frame`]
    /// until it returns `Ok(None)` before feeding more, so that at most one
    /// chunk beyond a checked frame is ever buffered.
    pub fn feed(&mut self, chunk: &[u8]) {
        if self.failure.is_none() {
            self.buffer.extend_from_slice(chunk);
        }
    }

    /// Returns the number of bytes buffered and not yet yielded as a frame.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    /// Returns the next whole frame, or `Ok(None)` when more bytes are needed.
    ///
    /// # Errors
    ///
    /// Returns a bad-magic, unsupported-version, unknown-frame-type,
    /// unexpected-frame-type, frame-too-large or invalid-payload-length error
    /// for a faulty header, and the same error on every later call.
    pub fn next_frame(&mut self) -> Result<Option<Frame>, ProtocolError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        match self.try_next_frame() {
            Ok(frame) => Ok(frame),
            Err(error) => Err(self.fail(error)),
        }
    }

    /// Returns the next whole frame decoded as an engine event, or `Ok(None)`
    /// when more bytes are needed.
    ///
    /// # Errors
    ///
    /// Returns the errors of [`FrameDecoder::next_frame`] and of
    /// [`Event::decode`]; either finishes the decoder.
    pub fn next_event(&mut self) -> Result<Option<Event>, ProtocolError> {
        let Some(frame) = self.next_frame()? else {
            return Ok(None);
        };
        match Event::decode(&frame) {
            Ok(event) => Ok(Some(event)),
            Err(error) => Err(self.fail(error)),
        }
    }

    /// Reports whether the stream ended on a frame boundary. Call it at end of
    /// stream, after pulling every frame.
    ///
    /// # Errors
    ///
    /// Returns a truncated-frame error when part of a frame is buffered, or
    /// the error that finished the decoder.
    pub fn finish(&self) -> Result<(), ProtocolError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.buffer.is_empty() {
            Ok(())
        } else {
            Err(ProtocolError::TruncatedFrame {
                buffered: self.buffer.len(),
            })
        }
    }

    fn fail(&mut self, error: ProtocolError) -> ProtocolError {
        self.failure = Some(error.clone());
        self.buffer = BytesMut::new();
        error
    }

    fn try_next_frame(&mut self) -> Result<Option<Frame>, ProtocolError> {
        if self.buffer.len() < FRAME_HEADER_BYTES {
            return Ok(None);
        }
        let mut raw_header = [0u8; FRAME_HEADER_BYTES];
        raw_header.copy_from_slice(&self.buffer[..FRAME_HEADER_BYTES]);
        let header = FrameHeader::decode_for(&raw_header, Some(self.accepts))?;
        let payload_len =
            usize::try_from(header.payload_len).map_err(|_| ProtocolError::FrameTooLarge {
                frame_type: header.frame_type,
                payload_len: header.payload_len,
                maximum: MAX_FRAME_PAYLOAD_BYTES,
            })?;
        let frame_len = FRAME_HEADER_BYTES + payload_len;
        if self.buffer.len() < frame_len {
            self.buffer.reserve(frame_len - self.buffer.len());
            return Ok(None);
        }
        let whole = self.buffer.split_to(frame_len).freeze();
        Ok(Some(Frame {
            frame_type: header.frame_type,
            payload: whole.slice(FRAME_HEADER_BYTES..),
        }))
    }
}

impl fmt::Debug for FrameDecoder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FrameDecoder")
            .field("buffered_len", &self.buffer.len())
            .field("accepts", &self.accepts)
            .field("failure", &self.failure)
            .finish()
    }
}
