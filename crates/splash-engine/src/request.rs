//! A generation request and what its stream yields.

use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use splash_protocol::{
    ConstraintMode, DoneEvent, FLAG_STRICT_THINKING, FLAG_THINKING_RETURNS, FinishReason,
    IssueCode, Priority, RequestFrame, Sampling, TextRequest, ThinkingBudget,
};
use tokio::time::Instant;

use crate::error::EngineError;
use crate::masks::MaskProvider;
use crate::observation::FrameObserver;
use crate::pixels::GenerationImage;
use crate::rejection::RejectionSink;

pub(crate) type Retention = Option<Arc<dyn Send + Sync>>;

/// Optional request-local generation controls for [`crate::ProcessEngine::submit_with`].
/// The default submits plain text. Each request owns its own mutable matcher.
#[derive(Default)]
pub struct GenerationOptions {
    /// Images in the order their placeholder runs occur in the prompt.
    pub images: Vec<GenerationImage>,
    /// Supplying a provider selects token-mask generation.
    pub masks: Option<Box<dyn MaskProvider>>,
    /// Model-specific reasoning delimiters and limit.
    pub thinking_budget: Option<ThinkingBudget>,
    /// Suppress stop tokens during budgeted, unconstrained reasoning.
    pub strict_thinking: bool,
    /// Allow the model to reopen reasoning with the budget's start tokens.
    pub thinking_returns: bool,
    /// Suppress stop tokens for the entire unconstrained generation.
    pub ignore_end_of_sequence: bool,
    /// Trusted in-process observation of this request only.
    pub observer: Option<Arc<dyn FrameObserver>>,
    /// Private one-use comparison for a native rejection of this submission.
    pub rejection: Option<RejectionSink>,
    /// Optional host reservation. The last owner releases it after the route,
    /// workers and input-bearing writes have dropped their buffers. Its
    /// destructor must be nonblocking. Nothing is sent over the pipe.
    pub retention: Option<Arc<dyn Send + Sync>>,
}

/// One generation request. Image and constraint controls travel separately.
///
/// The supervisor assigns the request id and turns `deadline` into the two
/// deadline fields of the wire. `Debug` prints the prompt's token count, never
/// its token ids.
#[derive(Clone, PartialEq)]
pub struct GenerationRequest {
    /// The prompt; 1 to 2^20 tokens.
    pub prompt_tokens: Vec<u32>,
    /// Most output tokens; 1 to 2^20.
    pub max_output_tokens: u32,
    /// Token selection.
    pub sampling: Sampling,
    /// Sampling seed.
    pub seed: u64,
    /// Trailing prompt tokens that are the chat template's generation prompt;
    /// zero when unknown.
    pub generation_prompt_tokens: u32,
    /// Where the prompt's head (system prompt and tools) ends; zero without one.
    pub head_tokens: u32,
    /// The 128-bit cache salt, derived by the caller on the server side.
    pub cache_salt: u128,
    /// How long the request may take, counted from the call to `submit`.
    /// `Duration::MAX` means no deadline.
    pub deadline: Duration,
    /// Scheduling class.
    pub priority: Priority,
}

impl fmt::Debug for GenerationRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GenerationRequest")
            .field("prompt_token_count", &self.prompt_tokens.len())
            .field("max_output_tokens", &self.max_output_tokens)
            .field("sampling", &self.sampling)
            .field("generation_prompt_tokens", &self.generation_prompt_tokens)
            .field("head_tokens", &self.head_tokens)
            .field("has_cache_salt", &(self.cache_salt != 0))
            .field("deadline", &self.deadline)
            .field("priority", &self.priority)
            .finish_non_exhaustive()
    }
}

impl GenerationRequest {
    /// Encodes the request as a whole Request frame.
    ///
    /// `received_at` is when the caller submitted it and `now` is when the
    /// frame is built; the time between them is taken off the deadline.
    pub(crate) fn into_frame(
        self,
        request_id: u64,
        received_at: Instant,
        now: Instant,
        options: &mut GenerationOptions,
    ) -> Result<Vec<u8>, EngineError> {
        let waited = now.saturating_duration_since(received_at);
        let remaining = self
            .deadline
            .checked_sub(waited)
            .filter(|left| !left.is_zero())
            .ok_or_else(|| {
                EngineError::request(
                    "deadline_exceeded",
                    "the deadline passed before the request reached the engine",
                    false,
                )
            })?;
        let (absolute_deadline_unix_micros, remaining_deadline_micros) = wire_deadline(remaining);
        let request = TextRequest {
            request_id,
            priority: self.priority,
            absolute_deadline_unix_micros,
            remaining_deadline_micros,
            max_output_tokens: self.max_output_tokens,
            prompt_tokens: self.prompt_tokens,
            sampling: self.sampling,
            seed: self.seed,
            generation_prompt_tokens: self.generation_prompt_tokens,
            head_tokens: self.head_tokens,
            ignore_end_of_sequence: options.ignore_end_of_sequence,
            return_progress: false,
            cache_salt: self.cache_salt,
        };
        let mut request = RequestFrame::from(request);
        request.image_spans = options.images.iter()
            .map(GenerationImage::span)
            .collect::<Result<_, _>>()?;
        if options.masks.is_some() {
            request.constraint = ConstraintMode::TokenMask;
        }
        request.thinking_budget = options.thinking_budget.take();
        if options.strict_thinking {
            request.flags |= FLAG_STRICT_THINKING;
        }
        if options.thinking_returns {
            request.flags |= FLAG_THINKING_RETURNS;
        }
        request.encode().map_err(|error| {
            let code = error.issue_code().map_or("invalid_request", IssueCode::name);
            EngineError::request(code, error.to_string(), false)
        })
    }
}

/// The wire's two deadline fields for a budget that starts now: the absolute
/// deadline in microseconds since the Unix epoch, and the budget itself in
/// microseconds.
///
/// This follows `_wire_deadline` in upstream's `server/runtime.py`: the wall
/// clock is read first, the budget is at least one microsecond, and a budget
/// too large for the field saturates at the largest value the wire holds.
fn wire_deadline(remaining: Duration) -> (u64, u64) {
    let wall = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| u64::try_from(since.as_micros()).unwrap_or(u64::MAX));
    let limit = u64::MAX - wall;
    let micros = u64::try_from(remaining.as_micros())
        .unwrap_or(u64::MAX)
        .min(limit)
        .max(1);
    (wall.saturating_add(micros), micros)
}

/// Why a request ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Finish {
    /// A stop token, or a stop the caller asked for.
    Stop,
    /// The output limit, the context or a bound of the engine's own.
    Length,
    /// The caller cancelled it, or stopped it before its first token.
    Cancelled,
}

impl From<FinishReason> for Finish {
    fn from(reason: FinishReason) -> Self {
        match reason {
            FinishReason::Stop => Self::Stop,
            FinishReason::Length => Self::Length,
            FinishReason::Cancelled => Self::Cancelled,
        }
    }
}

/// The engine's account of a finished request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// Why it ended.
    pub finish: Finish,
    /// Prompt tokens.
    pub prompt_tokens: u32,
    /// Output tokens.
    pub completion_tokens: u32,
    /// A native bound ended generation before the requested maximum.
    pub bounded: bool,
    /// Prompt tokens reused from another request's blocks.
    pub deduplicated_tokens: u32,
    /// Tokens proposed by the draft.
    pub drafted_tokens: u32,
    /// Draft tokens retained by verification.
    pub accepted_draft_tokens: u32,
    /// Decode steps verifying a draft.
    pub draft_cycles: u32,
    /// Microseconds from start to first token.
    pub prefill_micros: u64,
    /// Microseconds from first token to end.
    pub decode_micros: u64,
    /// Microseconds from arrival at the engine to end.
    pub wall_micros: u64,
}

impl From<&DoneEvent> for Completion {
    fn from(done: &DoneEvent) -> Self {
        Self {
            finish: done.reason.into(),
            prompt_tokens: done.prompt_tokens,
            completion_tokens: done.completion_tokens,
            bounded: done.bounded,
            deduplicated_tokens: done.deduplicated_tokens,
            drafted_tokens: done.drafted_tokens,
            accepted_draft_tokens: done.accepted_draft_tokens,
            draft_cycles: done.draft_cycles,
            prefill_micros: done.prefill_micros,
            decode_micros: done.decode_micros,
            wall_micros: done.wall_micros,
        }
    }
}

/// One item of a request's stream.
///
/// A stream yields at most one `Started`, then `Tokens` batches, then exactly
/// one terminal item, `Done` or `Failed`, and then ends. `Debug` prints a
/// batch's token count, never its token ids.
#[derive(Clone, PartialEq)]
pub enum RequestEvent {
    /// The engine started the request.
    Started {
        /// Prompt tokens whose state the engine's cache already held.
        matched_prompt_tokens: u32,
    },
    /// Output tokens, in order. Batches may be merged on the way.
    Tokens(Vec<u32>),
    /// The request ended.
    Done(Completion),
    /// The request failed.
    Failed(EngineError),
}

impl RequestEvent {
    /// Whether this item ends the stream.
    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Done(_) | Self::Failed(_))
    }
}

impl fmt::Debug for RequestEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Started {
                matched_prompt_tokens,
            } => formatter
                .debug_struct("Started")
                .field("matched_prompt_tokens", matched_prompt_tokens)
                .finish(),
            Self::Tokens(tokens) => formatter
                .debug_struct("Tokens")
                .field("token_count", &tokens.len())
                .finish(),
            Self::Done(completion) => formatter.debug_tuple("Done").field(completion).finish(),
            Self::Failed(error) => formatter.debug_tuple("Failed").field(error).finish(),
        }
    }
}
