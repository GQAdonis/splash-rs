//! Frames sent to the native engine.

use crate::enums::FrameType;
use crate::error::ProtocolError;
use crate::header::Frame;
use crate::limits::{CORRELATION_BYTES, REQUEST_END_BYTES};
use crate::mask::MaskResponse;
use crate::pixels::ImagePixels;
use crate::request::RequestFrame;
use crate::wire::{Reader, frame_buffer, put_u64};

/// A client frame this codec encodes and decodes.
///
/// GpuShare is not represented.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientFrame {
    /// Start a generation or score request.
    Request(Box<RequestFrame>),
    /// Answer one outstanding mask request.
    MaskResponse(MaskResponse),
    /// Supply the RGB bytes of one requested span.
    ImagePixels(ImagePixels),
    /// End a request as cancelled.
    Cancel {
        /// The request to cancel; non-zero.
        request_id: u64,
    },
    /// End a request as a completed stop; a request with no output yet is cancelled.
    Stop {
        /// The request to stop; non-zero.
        request_id: u64,
    },
    /// Ask for the status document; answered by StatusJson with the same id.
    StatusRequest {
        /// Echoed in the answer.
        correlation_id: u64,
    },
    /// Ask the engine to release its weights; answered by StatusJson with the same id.
    ReleaseRequest {
        /// Echoed in the answer.
        correlation_id: u64,
    },
}

impl ClientFrame {
    /// Returns the frame type this message is sent as.
    #[must_use]
    pub fn frame_type(&self) -> FrameType {
        match self {
            Self::Request(_) => FrameType::Request,
            Self::MaskResponse(_) => FrameType::MaskResponse,
            Self::ImagePixels(_) => FrameType::ImagePixels,
            Self::Cancel { .. } => FrameType::Cancel,
            Self::Stop { .. } => FrameType::Stop,
            Self::StatusRequest { .. } => FrameType::StatusRequest,
            Self::ReleaseRequest { .. } => FrameType::ReleaseRequest,
        }
    }

    /// Validates the message and writes it as a whole frame, header included.
    ///
    /// # Errors
    ///
    /// Returns the first request, mask or image response rule broken, or an
    /// invalid-request-id error for a Cancel or Stop that names request zero.
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        match self {
            Self::Request(request) => request.encode(),
            Self::MaskResponse(response) => response.encode(),
            Self::ImagePixels(response) => response.encode(),
            Self::Cancel { request_id } => encode_cancel(*request_id),
            Self::Stop { request_id } => encode_stop(*request_id),
            Self::StatusRequest { correlation_id } => Ok(encode_status_request(*correlation_id)),
            Self::ReleaseRequest { correlation_id } => Ok(encode_release_request(*correlation_id)),
        }
    }

    /// Decodes a client frame.
    ///
    /// A Request is read by [`RequestFrame::decode`], which checks its layout
    /// but not the request rules.
    ///
    /// # Errors
    ///
    /// Returns an unsupported-frame-type error for GpuShare,
    /// an unexpected-frame-type error for an engine event, and a
    /// layout or request-id error for a malformed payload.
    pub fn decode(frame: &Frame) -> Result<Self, ProtocolError> {
        match frame.frame_type {
            FrameType::Request => {
                RequestFrame::decode(&frame.payload).map(|request| Self::Request(Box::new(request)))
            }
            FrameType::Cancel => Ok(Self::Cancel {
                request_id: decode_request_end(frame)?,
            }),
            FrameType::Stop => Ok(Self::Stop {
                request_id: decode_request_end(frame)?,
            }),
            FrameType::StatusRequest => Ok(Self::StatusRequest {
                correlation_id: decode_id(frame)?,
            }),
            FrameType::ReleaseRequest => Ok(Self::ReleaseRequest {
                correlation_id: decode_id(frame)?,
            }),
            FrameType::MaskResponse => MaskResponse::decode(&frame.payload).map(Self::MaskResponse),
            FrameType::ImagePixels => ImagePixels::decode(&frame.payload).map(Self::ImagePixels),
            frame_type @ FrameType::GpuShare => {
                Err(ProtocolError::UnsupportedFrameType { frame_type })
            }
            frame_type => Err(ProtocolError::UnexpectedFrameType { frame_type }),
        }
    }
}

fn decode_id(frame: &Frame) -> Result<u64, ProtocolError> {
    let mut reader = Reader::new(frame.frame_type, &frame.payload);
    let id = reader.u64()?;
    reader.finish()?;
    Ok(id)
}

fn decode_request_end(frame: &Frame) -> Result<u64, ProtocolError> {
    let request_id = decode_id(frame)?;
    if request_id == 0 {
        return Err(ProtocolError::InvalidRequestId {
            frame_type: frame.frame_type,
        });
    }
    Ok(request_id)
}

fn encode_id(frame_type: FrameType, id: u64, payload_len: u64) -> Vec<u8> {
    let mut buffer = frame_buffer(frame_type, payload_len as usize);
    put_u64(&mut buffer, id);
    buffer
}

fn encode_request_end(frame_type: FrameType, request_id: u64) -> Result<Vec<u8>, ProtocolError> {
    if request_id == 0 {
        return Err(ProtocolError::InvalidRequestId { frame_type });
    }
    Ok(encode_id(frame_type, request_id, REQUEST_END_BYTES))
}

/// Writes a Cancel frame.
///
/// # Errors
///
/// Returns an invalid-request-id error when `request_id` is zero.
pub fn encode_cancel(request_id: u64) -> Result<Vec<u8>, ProtocolError> {
    encode_request_end(FrameType::Cancel, request_id)
}

/// Writes a Stop frame.
///
/// # Errors
///
/// Returns an invalid-request-id error when `request_id` is zero.
pub fn encode_stop(request_id: u64) -> Result<Vec<u8>, ProtocolError> {
    encode_request_end(FrameType::Stop, request_id)
}

/// Writes a StatusRequest frame.
#[must_use]
pub fn encode_status_request(correlation_id: u64) -> Vec<u8> {
    encode_id(FrameType::StatusRequest, correlation_id, CORRELATION_BYTES)
}

/// Writes a ReleaseRequest frame.
#[must_use]
pub fn encode_release_request(correlation_id: u64) -> Vec<u8> {
    encode_id(FrameType::ReleaseRequest, correlation_id, CORRELATION_BYTES)
}
