//! Typed values of the single-byte and frame-type fields on the wire.

use std::fmt;

/// Defines an enum whose variants are exactly the values the protocol assigns
/// to one wire field, with checked conversion from the raw value.
macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident: $repr:ident {
            $( $(#[$variant_meta:meta])* $variant:ident = $value:literal, )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[repr($repr)]
        $vis enum $name {
            $( $(#[$variant_meta])* $variant = $value, )+
        }

        impl $name {
            /// Returns the variant for a wire value, or `None` when the protocol defines none.
            #[must_use]
            pub const fn from_wire(raw: $repr) -> Option<Self> {
                match raw {
                    $( $value => Some(Self::$variant), )+
                    _ => None,
                }
            }

            /// Returns the value written on the wire.
            #[must_use]
            pub const fn to_wire(self) -> $repr {
                self as $repr
            }
        }
    };
}

wire_enum! {
    /// The frame type field of the header.
    pub enum FrameType: u16 {
        /// Client: start a generation or score request.
        Request = 0x0001,
        /// Client: cancel a request.
        Cancel = 0x0002,
        /// Client: answer a mask request.
        MaskResponse = 0x0003,
        /// Client: ask for the status document.
        StatusRequest = 0x0004,
        /// Client: ask the engine to release its weights.
        ReleaseRequest = 0x0005,
        /// Client: end a request as a completed stop.
        Stop = 0x0006,
        /// Client: set the GPU share.
        GpuShare = 0x0007,
        /// Client: the pixels of one image.
        ImagePixels = 0x0008,
        /// Engine: ready to serve.
        Ready = 0x0100,
        /// Engine: a request started.
        Start = 0x0101,
        /// Engine: a batch of output tokens.
        Tokens = 0x0102,
        /// Engine: asks for constraint masks.
        MaskRequest = 0x0103,
        /// Engine: a request ended.
        Done = 0x0104,
        /// Engine: a request or the engine failed.
        Error = 0x0105,
        /// Engine: the status document.
        StatusJson = 0x0107,
        /// Engine: prompt prefill progress.
        PromptProgress = 0x0108,
        /// Engine: the start failed; sent in place of Ready.
        StartFailed = 0x0109,
        /// Engine: warm-up progress before Ready.
        Warming = 0x010A,
        /// Engine: asks for the pixels of a request's images.
        PixelsRequest = 0x010B,
    }
}

/// Which side of the pipe sends a frame type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameDirection {
    /// Frames the gateway writes to the engine.
    ClientToEngine,
    /// Events the engine writes to the gateway.
    EngineToClient,
}

impl FrameType {
    /// Returns the side that sends this frame type.
    #[must_use]
    pub const fn direction(self) -> FrameDirection {
        match self {
            Self::Request
            | Self::Cancel
            | Self::MaskResponse
            | Self::StatusRequest
            | Self::ReleaseRequest
            | Self::Stop
            | Self::GpuShare
            | Self::ImagePixels => FrameDirection::ClientToEngine,
            Self::Ready
            | Self::Start
            | Self::Tokens
            | Self::MaskRequest
            | Self::Done
            | Self::Error
            | Self::StatusJson
            | Self::PromptProgress
            | Self::StartFailed
            | Self::Warming
            | Self::PixelsRequest => FrameDirection::EngineToClient,
        }
    }

    /// Returns the engine's name for this frame type.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Request => "request",
            Self::Cancel => "cancel",
            Self::MaskResponse => "mask_response",
            Self::StatusRequest => "status_request",
            Self::ReleaseRequest => "release_request",
            Self::Stop => "stop",
            Self::GpuShare => "gpu_share",
            Self::ImagePixels => "image_pixels",
            Self::Ready => "ready",
            Self::Start => "start",
            Self::Tokens => "tokens",
            Self::MaskRequest => "mask_request",
            Self::Done => "done",
            Self::Error => "error",
            Self::StatusJson => "status_json",
            Self::PromptProgress => "prompt_progress",
            Self::StartFailed => "start_failed",
            Self::Warming => "warming",
            Self::PixelsRequest => "pixels_request",
        }
    }
}

impl fmt::Display for FrameType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

wire_enum! {
    /// The priority byte of a request.
    pub enum Priority: u8 {
        /// Served before normal requests.
        Foreground = 0,
        /// The default class.
        Normal = 1,
        /// Served after normal requests.
        Background = 2,
    }
}

wire_enum! {
    /// The constraint byte of a request.
    pub enum ConstraintMode: u8 {
        /// Unconstrained output.
        None = 0,
        /// Output constrained by token masks the client supplies.
        TokenMask = 1,
    }
}

wire_enum! {
    /// Why a request ended, from a Done frame.
    pub enum FinishReason: u8 {
        /// A stop token or a client Stop frame.
        Stop = 0,
        /// The output limit, the context or an engine bound.
        Length = 1,
        /// A client Cancel frame, or a Stop before the first token.
        Cancelled = 2,
    }
}

wire_enum! {
    /// How far a failure reaches, from an Error frame.
    pub enum FailureClass: u8 {
        /// One request failed; the stream stays usable.
        RequestError = 1,
        /// The engine must be replaced.
        EngineUnhealthy = 2,
        /// Framing is no longer trusted; the stream must close.
        ProtocolFatal = 3,
    }
}

impl FailureClass {
    /// Returns whether the connection must close after a failure of this class.
    #[must_use]
    pub const fn connection_must_close(self) -> bool {
        !matches!(self, Self::RequestError)
    }
}

wire_enum! {
    /// Why a start failed, from a StartFailed frame.
    pub enum StartFailureKind: u8 {
        /// A defect or a failure the engine does not class.
        Internal = 0,
        /// The host had too little free memory.
        HostMemory = 1,
        /// Metal refused an allocation the budget allowed.
        DriverAllocation = 2,
        /// The plan's floors exceed the Metal memory budget.
        MemoryBudget = 3,
        /// The requested context exceeds what the plan holds.
        ContextBudget = 4,
        /// A setting the engine refuses.
        Configuration = 5,
        /// The model's files cannot be served.
        Model = 6,
        /// This Mac cannot run the engine.
        Device = 7,
        /// A start command ran out of GPU memory.
        CommandMemory = 8,
    }
}

wire_enum! {
    /// What bounds a start shortfall, from a StartFailed frame.
    pub enum ShortfallBound: u8 {
        /// The Metal budget this Mac gives.
        DeviceMemory = 0,
        /// The budget the operator set.
        MaxMemory = 1,
        /// The SSD cache's room for spilled KV.
        Disk = 2,
    }
}

wire_enum! {
    /// Where the state a request resumed from was, from a Start frame.
    pub enum StateSource: u8 {
        /// A cold start.
        None = 0,
        /// A copy in memory.
        Memory = 1,
        /// The SSD cache's copy.
        Disk = 2,
    }
}

wire_enum! {
    /// Why a start's cache reuse stopped, from a Start frame.
    pub enum ReuseEnd: u8 {
        /// Nothing matched.
        NothingMatched = 0,
        /// The prompt parts from the cache where the matched KV ends.
        PrefixEnd = 1,
        /// KV matched past the state the request resumed from.
        KvWithoutState = 2,
        /// A read from the SSD cache failed.
        DiskReadFailed = 3,
    }
}

wire_enum! {
    /// What a request that cannot fit even alone lacked, from an Error frame.
    pub enum CapacityLimit: u8 {
        /// Not a capacity failure.
        None = 0,
        /// Memory.
        Memory = 1,
        /// Memory beside its images.
        ImageMemory = 2,
        /// An SSD cache that takes no writes.
        ClosedDisk = 3,
        /// The SSD cache's quota of active KV.
        DiskQuota = 4,
    }
}

/// The engine's protocol issue codes (`IssueCode` in `Protocol.hpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IssueCode {
    /// The frame magic is not `SPLH`.
    BadMagic,
    /// The header version is not the compiled one.
    UnsupportedVersion,
    /// The frame type is undefined or not accepted on the stream.
    UnknownFrameType,
    /// The payload length exceeds the frame type's maximum.
    FrameTooLarge,
    /// The payload length does not match the frame's layout.
    InvalidPayloadLength,
    /// The stream ended inside a frame.
    TruncatedFrame,
    /// A request id is zero.
    InvalidRequestId,
    /// A field holds a value the protocol does not define.
    InvalidEnumValue,
    /// A deadline is zero.
    InvalidDeadline,
    /// A sampling value is out of range.
    InvalidSampling,
    /// A count breaks a rule of its frame.
    InvalidCount,
    /// A constraint rule is broken.
    InvalidConstraint,
    /// An Error frame's classification is inconsistent.
    InvalidErrorClassification,
    /// A count or size exceeds its limit.
    LimitExceeded,
    /// A value does not fit its field.
    IntegerOverflow,
}

impl IssueCode {
    /// Returns the engine's name for this code.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::BadMagic => "bad_magic",
            Self::UnsupportedVersion => "unsupported_version",
            Self::UnknownFrameType => "unknown_frame_type",
            Self::FrameTooLarge => "frame_too_large",
            Self::InvalidPayloadLength => "invalid_payload_length",
            Self::TruncatedFrame => "truncated_frame",
            Self::InvalidRequestId => "invalid_request_id",
            Self::InvalidEnumValue => "invalid_enum_value",
            Self::InvalidDeadline => "invalid_deadline",
            Self::InvalidSampling => "invalid_sampling",
            Self::InvalidCount => "invalid_count",
            Self::InvalidConstraint => "invalid_constraint",
            Self::InvalidErrorClassification => "invalid_error_classification",
            Self::LimitExceeded => "limit_exceeded",
            Self::IntegerOverflow => "integer_overflow",
        }
    }
}
