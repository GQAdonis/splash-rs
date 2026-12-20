//! The Request frame in full: every field of the wire layout.
//!
//! Payload layout (offsets in bytes), from `Protocol.hpp`:
//!
//! ```text
//!   0 u64 request id                 66 u64 seed
//!   8 u8  priority                   74 u32 score token count
//!   9 u8  constraint                 78 u32 generation prompt tokens
//!  10 u64 absolute deadline (us)     82 u32 flags
//!  18 u64 remaining deadline (us)    86 u64 cache salt low, u64 cache salt high
//!  26 u32 max output tokens         102 u32 thinking budget tokens
//!  30 u32 prompt token count        106 u32 thinking end token count
//!  34 u32 image span count          110 u32 thinking also-ends token
//!  38 f32 temperature, f32 top_p,   114 u32 head tokens
//!     u32 top_k, f32 presence,      118 u32 thinking start token count
//!     f32 frequency, f32 repetition,
//!     f32 min_p
//! ```
//!
//! then the prompt tokens, the 40-byte image spans, the score tokens, the
//! thinking end tokens and the thinking start tokens.

use std::fmt;

use crate::enums::{ConstraintMode, FrameType, Priority};
use crate::error::ProtocolError;
use crate::limits::{
    IMAGE_SPAN_BYTES, MAX_IMAGE_SPANS, MAX_PROMPT_TOKENS, MAX_SCORE_TOKENS,
    MAX_THINKING_END_TOKENS, MAX_THINKING_START_TOKENS, NO_THINKING_BUDGET, REQUEST_FIXED_BYTES,
};
use crate::wire::{Reader, frame_buffer, put_f32, put_u32, put_u64, put_words};

/// Request flag, bit 0: never select the model's stop tokens, so generation
/// runs to its output limit. Only unconstrained generation may carry it.
pub const FLAG_IGNORE_END_OF_SEQUENCE: u32 = 1;
/// Request flag, bit 1: send PromptProgress events while the prompt prefills.
pub const FLAG_RETURN_PROGRESS: u32 = 1 << 1;
/// Request flag, bit 2: while thinking is open, never select the stop tokens.
/// Only unconstrained generation with a thinking budget may carry it.
pub const FLAG_STRICT_THINKING: u32 = 1 << 2;
/// Request flag, bit 3: the model opens its thinking again after text. Only a
/// request whose thinking budget has start tokens may carry it.
pub const FLAG_THINKING_RETURNS: u32 = 1 << 3;
/// Every flag bit the protocol defines; any other bit is a request error.
pub const REQUEST_FLAG_MASK: u32 = FLAG_IGNORE_END_OF_SEQUENCE
    | FLAG_RETURN_PROGRESS
    | FLAG_STRICT_THINKING
    | FLAG_THINKING_RETURNS;

const FRAME: FrameType = FrameType::Request;
const NO_WORDS: &[u32] = &[];

/// A request's token selection, in wire order. The default is greedy
/// selection with nothing changing the logits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampling {
    /// Zero selects greedily; otherwise at least `f32::MIN_POSITIVE`.
    pub temperature: f32,
    /// Nucleus threshold, in (0, 1].
    pub top_p: f32,
    /// Keep the `top_k` most likely tokens; 0 keeps every token.
    pub top_k: u32,
    /// Presence penalty, in [-2, 2].
    pub presence_penalty: f32,
    /// Frequency penalty, in [-2, 2].
    pub frequency_penalty: f32,
    /// Repetition penalty, finite and above 0; 1 changes nothing.
    pub repetition_penalty: f32,
    /// Drop tokens less likely than `min_p` times the most likely, in [0, 1].
    pub min_p: f32,
}

impl Default for Sampling {
    fn default() -> Self {
        Self {
            temperature: 0.0,
            top_p: 1.0,
            top_k: 0,
            presence_penalty: 0.0,
            frequency_penalty: 0.0,
            repetition_penalty: 1.0,
            min_p: 0.0,
        }
    }
}

/// One image in the prompt: its placeholder token run, its patch grid, the
/// image's own pixel size inside that grid and a 128-bit content digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSpan {
    /// Index of the first placeholder token in the prompt.
    pub offset: u32,
    /// Number of placeholder tokens.
    pub tokens: u32,
    /// Grid height in patches.
    pub grid_height: u32,
    /// Grid width in patches.
    pub grid_width: u32,
    /// Height of the image's own pixels; zero means the whole grid.
    pub content_height: u32,
    /// Width of the image's own pixels; zero means the whole grid.
    pub content_width: u32,
    /// Low half of the content digest.
    pub digest_lo: u64,
    /// High half of the content digest.
    pub digest_hi: u64,
}

/// A cap on a request's thinking tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThinkingBudget {
    /// Most thinking tokens; below [`NO_THINKING_BUDGET`].
    pub tokens: u32,
    /// The tokens the engine selects to close the thinking block; 1 to 64.
    pub end: Vec<u32>,
    /// Another token that ends thinking where the request selects it first.
    pub also_ends: u32,
    /// The tokens the model opens its thinking with itself; at most 8.
    pub start: Vec<u32>,
}

/// Every field of a Request frame.
///
/// [`RequestFrame::decode`] followed by [`RequestFrame::encode`] reproduces a
/// valid payload byte for byte. `Debug` prints token counts, never token ids.
#[derive(Clone, PartialEq)]
pub struct RequestFrame {
    /// Request id, chosen by the client; non-zero.
    pub request_id: u64,
    /// Scheduling class.
    pub priority: Priority,
    /// Output constraint.
    pub constraint: ConstraintMode,
    /// Wall-clock deadline in microseconds since the Unix epoch; non-zero.
    pub absolute_deadline_unix_micros: u64,
    /// The sender's remaining budget in microseconds when it wrote the frame; non-zero.
    pub remaining_deadline_micros: u64,
    /// Most output tokens; zero for a score request, otherwise 1 to 2^20.
    pub max_output_tokens: u32,
    /// The prompt; 1 to 2^20 tokens.
    pub prompt_tokens: Vec<u32>,
    /// Sorted, non-overlapping image spans; empty for a text request.
    pub image_spans: Vec<ImageSpan>,
    /// Token selection.
    pub sampling: Sampling,
    /// Sampling seed.
    pub seed: u64,
    /// Option token ids of a score request; empty selects generation.
    pub score_tokens: Vec<u32>,
    /// Trailing prompt tokens that are the chat template's generation prompt.
    pub generation_prompt_tokens: u32,
    /// Where the prompt's head (system prompt and tools) ends; zero without one.
    pub head_tokens: u32,
    /// `FLAG_*` bits.
    pub flags: u32,
    /// The 128-bit cache salt; requests share cached state only within one salt.
    pub cache_salt: u128,
    /// The thinking budget, when thinking is capped.
    pub thinking_budget: Option<ThinkingBudget>,
}

/// The fixed 122 bytes of a request payload, as read.
struct Head {
    request_id: u64,
    priority: u8,
    constraint: u8,
    absolute_deadline_unix_micros: u64,
    remaining_deadline_micros: u64,
    max_output_tokens: u32,
    prompt_count: u32,
    span_count: u32,
    sampling: Sampling,
    seed: u64,
    score_count: u32,
    generation_prompt_tokens: u32,
    flags: u32,
    salt_lo: u64,
    salt_hi: u64,
    budget_tokens: u32,
    end_count: u32,
    also_ends: u32,
    head_tokens: u32,
    start_count: u32,
}

impl Head {
    fn read(reader: &mut Reader<'_>) -> Result<Self, ProtocolError> {
        Ok(Self {
            request_id: reader.u64()?,
            priority: reader.u8()?,
            constraint: reader.u8()?,
            absolute_deadline_unix_micros: reader.u64()?,
            remaining_deadline_micros: reader.u64()?,
            max_output_tokens: reader.u32()?,
            prompt_count: reader.u32()?,
            span_count: reader.u32()?,
            sampling: Sampling {
                temperature: reader.f32()?,
                top_p: reader.f32()?,
                top_k: reader.u32()?,
                presence_penalty: reader.f32()?,
                frequency_penalty: reader.f32()?,
                repetition_penalty: reader.f32()?,
                min_p: reader.f32()?,
            },
            seed: reader.u64()?,
            score_count: reader.u32()?,
            generation_prompt_tokens: reader.u32()?,
            flags: reader.u32()?,
            salt_lo: reader.u64()?,
            salt_hi: reader.u64()?,
            budget_tokens: reader.u32()?,
            end_count: reader.u32()?,
            also_ends: reader.u32()?,
            head_tokens: reader.u32()?,
            start_count: reader.u32()?,
        })
    }

    /// The count checks the engine makes before it reads the variable part.
    fn check_counts(&self) -> Result<(), ProtocolError> {
        let count = |reason| ProtocolError::InvalidCount {
            frame_type: FRAME,
            reason,
        };
        let limit = |reason| ProtocolError::LimitExceeded {
            frame_type: FRAME,
            reason,
        };
        if self.budget_tokens == NO_THINKING_BUDGET
            && (self.end_count != 0 || self.also_ends != 0 || self.start_count != 0)
        {
            return Err(count("thinking start and end tokens need a thinking budget"));
        }
        if self.end_count > MAX_THINKING_END_TOKENS {
            return Err(count("thinking end token count exceeds its limit"));
        }
        if self.start_count > MAX_THINKING_START_TOKENS {
            return Err(count("thinking start token count exceeds its limit"));
        }
        if self.score_count > MAX_SCORE_TOKENS {
            return Err(count("score option count exceeds its limit"));
        }
        if self.prompt_count > MAX_PROMPT_TOKENS {
            return Err(limit("prompt token count exceeds its limit"));
        }
        if self.span_count > MAX_IMAGE_SPANS {
            return Err(limit("image span count exceeds its limit"));
        }
        Ok(())
    }
}

fn read_image_span(reader: &mut Reader<'_>) -> Result<ImageSpan, ProtocolError> {
    Ok(ImageSpan {
        offset: reader.u32()?,
        tokens: reader.u32()?,
        grid_height: reader.u32()?,
        grid_width: reader.u32()?,
        content_height: reader.u32()?,
        content_width: reader.u32()?,
        digest_lo: reader.u64()?,
        digest_hi: reader.u64()?,
    })
}

impl RequestFrame {
    /// Reads a Request payload (the bytes after the frame header).
    ///
    /// This checks the layout and the counts that size it. It does not apply
    /// the request rules; [`RequestFrame::validate`] does.
    ///
    /// # Errors
    ///
    /// Returns an invalid-payload-length error when the payload does not match
    /// its counts, an invalid-enum-value error for an undefined priority or
    /// constraint, and an invalid-count or limit-exceeded error for a count
    /// past its limit.
    pub fn decode(payload: &[u8]) -> Result<Self, ProtocolError> {
        let mut reader = Reader::new(FRAME, payload);
        let head = Head::read(&mut reader)?;
        let priority =
            Priority::from_wire(head.priority).ok_or(ProtocolError::InvalidEnumValue {
                frame_type: FRAME,
                field: "priority",
                value: u32::from(head.priority),
            })?;
        let constraint =
            ConstraintMode::from_wire(head.constraint).ok_or(ProtocolError::InvalidEnumValue {
                frame_type: FRAME,
                field: "constraint",
                value: u32::from(head.constraint),
            })?;
        head.check_counts()?;
        let prompt_tokens = reader.words(head.prompt_count)?;
        let mut image_spans = Vec::with_capacity(head.span_count as usize);
        for _ in 0..head.span_count {
            image_spans.push(read_image_span(&mut reader)?);
        }
        let tail_words =
            u64::from(head.score_count) + u64::from(head.end_count) + u64::from(head.start_count);
        reader.require_remaining(
            tail_words * 4,
            "score or thinking token counts do not match the payload",
        )?;
        let score_tokens = reader.words(head.score_count)?;
        let end = reader.words(head.end_count)?;
        let start = reader.words(head.start_count)?;
        let thinking_budget = (head.budget_tokens != NO_THINKING_BUDGET).then_some(ThinkingBudget {
            tokens: head.budget_tokens,
            end,
            also_ends: head.also_ends,
            start,
        });
        Ok(Self {
            request_id: head.request_id,
            priority,
            constraint,
            absolute_deadline_unix_micros: head.absolute_deadline_unix_micros,
            remaining_deadline_micros: head.remaining_deadline_micros,
            max_output_tokens: head.max_output_tokens,
            prompt_tokens,
            image_spans,
            sampling: head.sampling,
            seed: head.seed,
            score_tokens,
            generation_prompt_tokens: head.generation_prompt_tokens,
            head_tokens: head.head_tokens,
            flags: head.flags,
            cache_salt: (u128::from(head.salt_hi) << 64) | u128::from(head.salt_lo),
            thinking_budget,
        })
    }

    /// Validates the request and writes it as a whole frame, header included.
    ///
    /// # Errors
    ///
    /// Returns the first rule [`RequestFrame::validate`] finds broken.
    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        self.validate()?;
        let (budget_tokens, end, also_ends, start) = match &self.thinking_budget {
            Some(budget) => (
                budget.tokens,
                budget.end.as_slice(),
                budget.also_ends,
                budget.start.as_slice(),
            ),
            None => (NO_THINKING_BUDGET, NO_WORDS, 0, NO_WORDS),
        };
        let word_count =
            self.prompt_tokens.len() + self.score_tokens.len() + end.len() + start.len();
        let payload_len = REQUEST_FIXED_BYTES as usize
            + word_count * 4
            + self.image_spans.len() * IMAGE_SPAN_BYTES as usize;
        let mut buffer = frame_buffer(FRAME, payload_len);
        put_u64(&mut buffer, self.request_id);
        buffer.push(self.priority.to_wire());
        buffer.push(self.constraint.to_wire());
        put_u64(&mut buffer, self.absolute_deadline_unix_micros);
        put_u64(&mut buffer, self.remaining_deadline_micros);
        put_u32(&mut buffer, self.max_output_tokens);
        put_u32(&mut buffer, self.prompt_tokens.len() as u32);
        put_u32(&mut buffer, self.image_spans.len() as u32);
        self.put_sampling(&mut buffer);
        put_u64(&mut buffer, self.seed);
        put_u32(&mut buffer, self.score_tokens.len() as u32);
        put_u32(&mut buffer, self.generation_prompt_tokens);
        put_u32(&mut buffer, self.flags);
        put_u64(&mut buffer, self.cache_salt as u64);
        put_u64(&mut buffer, (self.cache_salt >> 64) as u64);
        put_u32(&mut buffer, budget_tokens);
        put_u32(&mut buffer, end.len() as u32);
        put_u32(&mut buffer, also_ends);
        put_u32(&mut buffer, self.head_tokens);
        put_u32(&mut buffer, start.len() as u32);
        put_words(&mut buffer, &self.prompt_tokens);
        for span in &self.image_spans {
            put_image_span(&mut buffer, span);
        }
        put_words(&mut buffer, &self.score_tokens);
        put_words(&mut buffer, end);
        put_words(&mut buffer, start);
        Ok(buffer)
    }

    fn put_sampling(&self, buffer: &mut Vec<u8>) {
        put_f32(buffer, self.sampling.temperature);
        put_f32(buffer, self.sampling.top_p);
        put_u32(buffer, self.sampling.top_k);
        put_f32(buffer, self.sampling.presence_penalty);
        put_f32(buffer, self.sampling.frequency_penalty);
        put_f32(buffer, self.sampling.repetition_penalty);
        put_f32(buffer, self.sampling.min_p);
    }
}

fn put_image_span(buffer: &mut Vec<u8>, span: &ImageSpan) {
    put_u32(buffer, span.offset);
    put_u32(buffer, span.tokens);
    put_u32(buffer, span.grid_height);
    put_u32(buffer, span.grid_width);
    put_u32(buffer, span.content_height);
    put_u32(buffer, span.content_width);
    put_u64(buffer, span.digest_lo);
    put_u64(buffer, span.digest_hi);
}

impl fmt::Debug for RequestFrame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequestFrame")
            .field("request_id", &self.request_id)
            .field("priority", &self.priority)
            .field("constraint", &self.constraint)
            .field(
                "absolute_deadline_unix_micros",
                &self.absolute_deadline_unix_micros,
            )
            .field("remaining_deadline_micros", &self.remaining_deadline_micros)
            .field("max_output_tokens", &self.max_output_tokens)
            .field("prompt_token_count", &self.prompt_tokens.len())
            .field("image_span_count", &self.image_spans.len())
            .field("sampling", &self.sampling)
            .field("score_token_count", &self.score_tokens.len())
            .field("generation_prompt_tokens", &self.generation_prompt_tokens)
            .field("head_tokens", &self.head_tokens)
            .field("flags", &self.flags)
            .field("has_cache_salt", &(self.cache_salt != 0))
            .field("has_thinking_budget", &self.thinking_budget.is_some())
            .finish_non_exhaustive()
    }
}
