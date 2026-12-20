//! Engine events: the eleven frame types the engine writes.

use std::fmt;

use bytes::Bytes;

use crate::enums::{
    CapacityLimit, FailureClass, FinishReason, FrameType, ReuseEnd, ShortfallBound,
    StartFailureKind, StateSource,
};
use crate::error::ProtocolError;
use crate::status::StatusDocument;

/// Warm-up progress, sent before Ready once the engine holds its weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarmingEvent {
    /// Steps finished; at most `steps`.
    pub steps_done: u32,
    /// Steps in all; non-zero.
    pub steps: u32,
}

/// The engine is ready to serve. Sent once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyEvent {
    /// Requests the engine runs at once.
    pub max_concurrent_requests: u32,
    /// The context this start serves, in tokens.
    pub max_context_tokens: u32,
    /// Whether requests may carry image spans.
    pub vision: bool,
    /// The model's vocabulary size.
    pub vocabulary_size: u32,
    /// Rows of one mask request.
    pub mask_rows: u32,
    /// The tokens that end generation; non-empty, each inside the vocabulary.
    pub stop_tokens: Vec<u32>,
}

/// The start failed. Sent in place of Ready; the engine then exits.
#[derive(Clone, PartialEq, Eq)]
pub struct StartFailedEvent {
    /// Why the start failed.
    pub kind: StartFailureKind,
    /// What bounds the shortfall.
    pub bound: ShortfallBound,
    /// Bytes the plan needs; set for a memory-budget failure.
    pub required_bytes: u64,
    /// Bytes the budget gives; set for a memory-budget failure.
    pub budget_bytes: u64,
    /// The context the plan holds; set for a context-budget failure.
    pub plan_context_tokens: u32,
    /// The engine's description; invalid UTF-8 is replaced.
    pub message: String,
}

impl fmt::Debug for StartFailedEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StartFailedEvent")
            .field("kind", &self.kind)
            .field("bound", &self.bound)
            .field("message_bytes", &self.message.len())
            .finish_non_exhaustive()
    }
}

/// A request started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartEvent {
    /// The request.
    pub request_id: u64,
    /// The lane it runs on.
    pub lane: u32,
    /// Prompt tokens whose KV the cache matched.
    pub matched_prompt_tokens: u32,
    /// Tokens of the state it resumes from; zero for a cold start.
    pub prefix_tokens: u32,
    /// Where that state was.
    pub state_source: StateSource,
    /// Whether a matched block once held a state that is gone.
    pub lost_state: bool,
    /// Why reuse stopped.
    pub reuse_end: ReuseEnd,
    /// Tokens at that end.
    pub reuse_end_tokens: u32,
}

/// Prompt prefill progress, for a request that asked for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptProgressEvent {
    /// The request.
    pub request_id: u64,
    /// Prompt tokens processed so far.
    pub processed_tokens: u32,
    /// Microseconds since the request started.
    pub elapsed_micros: u64,
}

/// A batch of output tokens. `Debug` prints the count, never the ids.
#[derive(Clone, PartialEq, Eq)]
pub struct TokensEvent {
    /// The request.
    pub request_id: u64,
    /// Tokens emitted before this batch.
    pub sequence_offset: u32,
    /// The token ids; 1 to 4096.
    pub tokens: Vec<u32>,
}

impl fmt::Debug for TokensEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TokensEvent")
            .field("request_id", &self.request_id)
            .field("sequence_offset", &self.sequence_offset)
            .field("token_count", &self.tokens.len())
            .finish()
    }
}

/// The engine asks for constraint masks. Phase 1 never causes this event.
/// `Debug` prints the token count, never the ids.
#[derive(Clone, PartialEq, Eq)]
pub struct MaskRequestEvent {
    /// The request.
    pub request_id: u64,
    /// Id the answer must echo.
    pub mask_request_id: u64,
    /// Words in one mask row.
    pub words_per_mask: u32,
    /// The tokens to simulate; at most 32.
    pub simulation_tokens: Vec<u32>,
    /// Each token's parent index; the first is `0xFFFFFFFF`.
    pub parents: Vec<u32>,
}

impl fmt::Debug for MaskRequestEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MaskRequestEvent")
            .field("request_id", &self.request_id)
            .field("mask_request_id", &self.mask_request_id)
            .field("words_per_mask", &self.words_per_mask)
            .field("simulation_token_count", &self.simulation_tokens.len())
            .finish()
    }
}

/// The engine asks for the pixels of a request's images. Phase 1 never causes
/// this event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PixelsRequestEvent {
    /// The request.
    pub request_id: u64,
    /// Indices of the request's image spans, ascending and distinct.
    pub spans: Vec<u32>,
}

/// A request ended.
#[derive(Debug, Clone, PartialEq)]
pub struct DoneEvent {
    /// The request.
    pub request_id: u64,
    /// Why it ended.
    pub reason: FinishReason,
    /// A Length end short of the request's maximum, at a bound of the engine's own.
    pub bounded: bool,
    /// Prompt tokens.
    pub prompt_tokens: u32,
    /// Output tokens.
    pub completion_tokens: u32,
    /// Microseconds from start to first token.
    pub prefill_micros: u64,
    /// Microseconds from first token to end.
    pub decode_micros: u64,
    /// Microseconds from arrival to end.
    pub wall_micros: u64,
    /// Tokens whose KV was read from blocks another request computed.
    pub deduplicated_tokens: u32,
    /// Tokens the draft proposed.
    pub drafted_tokens: u32,
    /// Drafted tokens verification accepted.
    pub accepted_draft_tokens: u32,
    /// Decode steps that verified a draft.
    pub draft_cycles: u32,
    /// Logits of a score request's options; empty for generation.
    pub option_logits: Vec<f32>,
}

/// A request or the engine failed.
#[derive(Clone, PartialEq, Eq)]
pub struct ErrorEvent {
    /// How far the failure reaches.
    pub failure_class: FailureClass,
    /// The failed request; zero unless the class is a request error.
    pub request_id: u64,
    /// Whether a retry may succeed.
    pub retryable: bool,
    /// Seconds after which a retry may succeed; zero for at once.
    pub retry_after_seconds: u32,
    /// What a request that cannot fit even alone lacked.
    pub capacity_limit: CapacityLimit,
    /// The prompt tokens that would fit; zero where the engine cannot say.
    pub fits_tokens: u32,
    /// The engine's error code, such as `deadline_exceeded`; invalid UTF-8 is replaced.
    pub code: String,
    /// The engine's description; invalid UTF-8 is replaced.
    pub message: String,
}

impl fmt::Debug for ErrorEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ErrorEvent")
            .field("failure_class", &self.failure_class)
            .field("request_id", &self.request_id)
            .field("code", &self.code)
            .field("message_bytes", &self.message.len())
            .finish_non_exhaustive()
    }
}

/// The status document. `Debug` prints the JSON's length, not its bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct StatusJsonEvent {
    /// The id of the StatusRequest, ReleaseRequest or GpuShare it answers.
    pub correlation_id: u64,
    /// The JSON exactly as the engine wrote it; non-empty.
    pub json: Bytes,
}

impl StatusJsonEvent {
    /// Parses the JSON into a typed view, keeping the raw bytes.
    ///
    /// # Errors
    ///
    /// Returns an invalid-status-JSON error when the bytes are not a JSON
    /// object or a key Phase 1 reads has an unexpected type.
    pub fn document(&self) -> Result<StatusDocument, ProtocolError> {
        StatusDocument::parse(self.json.clone())
    }
}

impl fmt::Debug for StatusJsonEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StatusJsonEvent")
            .field("correlation_id", &self.correlation_id)
            .field("json_len", &self.json.len())
            .finish()
    }
}

/// One engine event.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Ready to serve.
    Ready(ReadyEvent),
    /// A request started.
    Start(StartEvent),
    /// A batch of output tokens.
    Tokens(TokensEvent),
    /// The engine asks for constraint masks.
    MaskRequest(MaskRequestEvent),
    /// A request ended.
    Done(DoneEvent),
    /// A request or the engine failed.
    Error(ErrorEvent),
    /// The status document.
    StatusJson(StatusJsonEvent),
    /// Prompt prefill progress.
    PromptProgress(PromptProgressEvent),
    /// The start failed.
    StartFailed(StartFailedEvent),
    /// Warm-up progress.
    Warming(WarmingEvent),
    /// The engine asks for image pixels.
    PixelsRequest(PixelsRequestEvent),
}

impl Event {
    /// Returns the frame type this event arrives as.
    #[must_use]
    pub fn frame_type(&self) -> FrameType {
        match self {
            Self::Ready(_) => FrameType::Ready,
            Self::Start(_) => FrameType::Start,
            Self::Tokens(_) => FrameType::Tokens,
            Self::MaskRequest(_) => FrameType::MaskRequest,
            Self::Done(_) => FrameType::Done,
            Self::Error(_) => FrameType::Error,
            Self::StatusJson(_) => FrameType::StatusJson,
            Self::PromptProgress(_) => FrameType::PromptProgress,
            Self::StartFailed(_) => FrameType::StartFailed,
            Self::Warming(_) => FrameType::Warming,
            Self::PixelsRequest(_) => FrameType::PixelsRequest,
        }
    }

    /// Returns the request this event belongs to, when it names one.
    #[must_use]
    pub fn request_id(&self) -> Option<u64> {
        match self {
            Self::Start(event) => Some(event.request_id),
            Self::Tokens(event) => Some(event.request_id),
            Self::MaskRequest(event) => Some(event.request_id),
            Self::Done(event) => Some(event.request_id),
            Self::PromptProgress(event) => Some(event.request_id),
            Self::PixelsRequest(event) => Some(event.request_id),
            Self::Error(event) => (event.request_id != 0).then_some(event.request_id),
            Self::Ready(_) | Self::StatusJson(_) | Self::StartFailed(_) | Self::Warming(_) => None,
        }
    }
}
