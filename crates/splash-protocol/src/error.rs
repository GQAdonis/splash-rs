//! The codec's error type.

use crate::enums::{FrameType, IssueCode};

/// Why a frame could not be encoded or decoded.
///
/// Variants mirror the engine's protocol issue codes; [`ProtocolError::issue_code`]
/// gives the engine's code. Errors carry frame types, sizes, counts and static
/// reasons only: never token ids, payload bytes or message text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProtocolError {
    /// The header does not start with `SPLH`.
    #[error("frame magic is not SPLH")]
    BadMagic,
    /// The header names a protocol version other than the compiled one.
    #[error("unsupported protocol version {found}, this codec speaks {expected}")]
    UnsupportedVersion {
        /// Version read from the header.
        found: u16,
        /// Version this codec speaks.
        expected: u16,
    },
    /// The header names a frame type the protocol does not define.
    #[error("unknown frame type {raw:#06x}")]
    UnknownFrameType {
        /// Raw frame type read from the header.
        raw: u16,
    },
    /// A defined frame type arrived on the stream of the other direction.
    #[error("{frame_type} frame is not accepted on this stream")]
    UnexpectedFrameType {
        /// The frame type that arrived.
        frame_type: FrameType,
    },
    /// A client frame type this codec does not encode or decode yet.
    #[error("{frame_type} frames are not supported by this codec")]
    UnsupportedFrameType {
        /// The frame type that was given.
        frame_type: FrameType,
    },
    /// The payload length exceeds the maximum for its frame type.
    #[error("{frame_type} payload length {payload_len} exceeds its limit {maximum}")]
    FrameTooLarge {
        /// The frame type.
        frame_type: FrameType,
        /// Declared or actual payload length in bytes.
        payload_len: u64,
        /// Largest payload the frame type allows.
        maximum: u64,
    },
    /// The payload length does not fit the frame's layout.
    #[error("{frame_type} payload length {payload_len} is invalid: {reason}")]
    InvalidPayloadLength {
        /// The frame type.
        frame_type: FrameType,
        /// Payload length in bytes.
        payload_len: u64,
        /// Which rule the length breaks.
        reason: &'static str,
    },
    /// The stream ended inside a frame.
    #[error("stream ended inside a frame with {buffered} bytes buffered")]
    TruncatedFrame {
        /// Bytes of the unfinished frame that had arrived.
        buffered: usize,
    },
    /// A request id that must be non-zero is zero.
    #[error("{frame_type} request id must be non-zero")]
    InvalidRequestId {
        /// The frame type.
        frame_type: FrameType,
    },
    /// A field holds a value the protocol does not define.
    #[error("{frame_type} field {field} holds undefined value {value}")]
    InvalidEnumValue {
        /// The frame type.
        frame_type: FrameType,
        /// The field's name.
        field: &'static str,
        /// The raw value.
        value: u32,
    },
    /// A request deadline is zero.
    #[error("request deadlines must be non-zero")]
    InvalidDeadline,
    /// A sampling value is out of range.
    #[error("invalid sampling: {reason}")]
    InvalidSampling {
        /// Which rule the sampling values break.
        reason: &'static str,
    },
    /// A count breaks a rule of its frame.
    #[error("{frame_type} count is invalid: {reason}")]
    InvalidCount {
        /// The frame type.
        frame_type: FrameType,
        /// Which rule the count breaks.
        reason: &'static str,
    },
    /// A constraint rule is broken.
    #[error("{frame_type} constraint is invalid: {reason}")]
    InvalidConstraint {
        /// The frame type.
        frame_type: FrameType,
        /// Which rule is broken.
        reason: &'static str,
    },
    /// An Error frame's classification fields contradict each other.
    #[error("error frame classification is invalid: {reason}")]
    InvalidErrorClassification {
        /// Which rule is broken.
        reason: &'static str,
    },
    /// A count or size exceeds its limit.
    #[error("{frame_type} limit exceeded: {reason}")]
    LimitExceeded {
        /// The frame type.
        frame_type: FrameType,
        /// Which limit is exceeded.
        reason: &'static str,
    },
    /// A value does not fit its field.
    #[error("{frame_type} integer overflow: {reason}")]
    IntegerOverflow {
        /// The frame type.
        frame_type: FrameType,
        /// Which value overflows.
        reason: &'static str,
    },
    /// The status document is not the JSON object the typed view expects.
    #[error("status JSON is invalid at line {line}, column {column}")]
    InvalidStatusJson {
        /// One-based line of the fault.
        line: usize,
        /// One-based column of the fault.
        column: usize,
    },
}

impl ProtocolError {
    /// Returns the engine's issue code for this error, or `None` for the one
    /// fault the engine's protocol does not name (an invalid status document).
    #[must_use]
    pub const fn issue_code(&self) -> Option<IssueCode> {
        match self {
            Self::BadMagic => Some(IssueCode::BadMagic),
            Self::UnsupportedVersion { .. } => Some(IssueCode::UnsupportedVersion),
            Self::UnknownFrameType { .. }
            | Self::UnexpectedFrameType { .. }
            | Self::UnsupportedFrameType { .. } => Some(IssueCode::UnknownFrameType),
            Self::FrameTooLarge { .. } => Some(IssueCode::FrameTooLarge),
            Self::InvalidPayloadLength { .. } => Some(IssueCode::InvalidPayloadLength),
            Self::TruncatedFrame { .. } => Some(IssueCode::TruncatedFrame),
            Self::InvalidRequestId { .. } => Some(IssueCode::InvalidRequestId),
            Self::InvalidEnumValue { .. } => Some(IssueCode::InvalidEnumValue),
            Self::InvalidDeadline => Some(IssueCode::InvalidDeadline),
            Self::InvalidSampling { .. } => Some(IssueCode::InvalidSampling),
            Self::InvalidCount { .. } => Some(IssueCode::InvalidCount),
            Self::InvalidConstraint { .. } => Some(IssueCode::InvalidConstraint),
            Self::InvalidErrorClassification { .. } => {
                Some(IssueCode::InvalidErrorClassification)
            }
            Self::LimitExceeded { .. } => Some(IssueCode::LimitExceeded),
            Self::IntegerOverflow { .. } => Some(IssueCode::IntegerOverflow),
            Self::InvalidStatusJson { .. } => None,
        }
    }
}
