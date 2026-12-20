//! The Phase 1 request: plain text generation.

use std::fmt;

use crate::enums::{ConstraintMode, Priority};
use crate::error::ProtocolError;
use crate::request::{
    FLAG_IGNORE_END_OF_SEQUENCE, FLAG_RETURN_PROGRESS, RequestFrame, Sampling,
};

/// A text generation request.
///
/// It cannot express a constraint, image spans, score tokens or a thinking
/// budget: on the wire those are always none, empty, empty and `0xFFFFFFFF`.
/// `Debug` prints the prompt's token count, never its token ids.
#[derive(Clone, PartialEq)]
pub struct TextRequest {
    /// Request id, chosen by the caller; non-zero and not already active.
    pub request_id: u64,
    /// Scheduling class.
    pub priority: Priority,
    /// Wall-clock deadline in microseconds since the Unix epoch; non-zero.
    pub absolute_deadline_unix_micros: u64,
    /// Remaining budget in microseconds at the time of encoding; non-zero.
    pub remaining_deadline_micros: u64,
    /// Most output tokens; 1 to 2^20.
    pub max_output_tokens: u32,
    /// The prompt; 1 to 2^20 tokens.
    pub prompt_tokens: Vec<u32>,
    /// Token selection.
    pub sampling: Sampling,
    /// Sampling seed.
    pub seed: u64,
    /// Trailing prompt tokens that are the chat template's generation prompt;
    /// zero when unknown. Must be below the prompt's token count.
    pub generation_prompt_tokens: u32,
    /// Where the prompt's head (system prompt and tools) ends; zero without
    /// one. Must be below the prompt's token count.
    pub head_tokens: u32,
    /// Never select the model's stop tokens; generation runs to the output limit.
    pub ignore_end_of_sequence: bool,
    /// Ask for PromptProgress events while the prompt prefills.
    pub return_progress: bool,
    /// The 128-bit cache salt. The caller derives it on the server side;
    /// requests share cached state only within one salt.
    pub cache_salt: u128,
}

impl TextRequest {
    /// Validates the request and writes it as a whole Request frame.
    ///
    /// # Errors
    ///
    /// Returns the first request rule broken (see [`RequestFrame::validate`]).
    pub fn encode(self) -> Result<Vec<u8>, ProtocolError> {
        RequestFrame::from(self).encode()
    }
}

impl From<TextRequest> for RequestFrame {
    fn from(request: TextRequest) -> Self {
        let mut flags = 0;
        if request.ignore_end_of_sequence {
            flags |= FLAG_IGNORE_END_OF_SEQUENCE;
        }
        if request.return_progress {
            flags |= FLAG_RETURN_PROGRESS;
        }
        Self {
            request_id: request.request_id,
            priority: request.priority,
            constraint: ConstraintMode::None,
            absolute_deadline_unix_micros: request.absolute_deadline_unix_micros,
            remaining_deadline_micros: request.remaining_deadline_micros,
            max_output_tokens: request.max_output_tokens,
            prompt_tokens: request.prompt_tokens,
            image_spans: Vec::new(),
            sampling: request.sampling,
            seed: request.seed,
            score_tokens: Vec::new(),
            generation_prompt_tokens: request.generation_prompt_tokens,
            head_tokens: request.head_tokens,
            flags,
            cache_salt: request.cache_salt,
            thinking_budget: None,
        }
    }
}

impl fmt::Debug for TextRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TextRequest")
            .field("request_id", &self.request_id)
            .field("priority", &self.priority)
            .field(
                "absolute_deadline_unix_micros",
                &self.absolute_deadline_unix_micros,
            )
            .field("remaining_deadline_micros", &self.remaining_deadline_micros)
            .field("max_output_tokens", &self.max_output_tokens)
            .field("prompt_token_count", &self.prompt_tokens.len())
            .field("sampling", &self.sampling)
            .field("generation_prompt_tokens", &self.generation_prompt_tokens)
            .field("head_tokens", &self.head_tokens)
            .field("ignore_end_of_sequence", &self.ignore_end_of_sequence)
            .field("return_progress", &self.return_progress)
            .field("has_cache_salt", &(self.cache_salt != 0))
            .finish_non_exhaustive()
    }
}
