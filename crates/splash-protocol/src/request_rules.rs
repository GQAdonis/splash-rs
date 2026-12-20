//! The request rules both sides apply before a Request frame is accepted.
//!
//! The order and the issue codes follow `_validated_request` in
//! `server/protocol.py`, the reference encoder, and `validateRequest` in
//! `Protocol.cpp`, the engine's decoder.

use crate::enums::{ConstraintMode, FrameType};
use crate::error::ProtocolError;
use crate::limits::{
    MAX_IMAGE_PATCHES, MAX_IMAGE_SPANS, MAX_OUTPUT_TOKENS, MAX_PROMPT_TOKENS, MAX_SCORE_TOKENS,
    MAX_THINKING_END_TOKENS, MAX_THINKING_START_TOKENS, MIN_SCORE_TOKENS, NO_THINKING_BUDGET,
};
use crate::request::{
    FLAG_IGNORE_END_OF_SEQUENCE, FLAG_STRICT_THINKING, FLAG_THINKING_RETURNS, REQUEST_FLAG_MASK,
    RequestFrame, Sampling,
};

const FRAME: FrameType = FrameType::Request;

fn count(reason: &'static str) -> ProtocolError {
    ProtocolError::InvalidCount {
        frame_type: FRAME,
        reason,
    }
}

fn limit(reason: &'static str) -> ProtocolError {
    ProtocolError::LimitExceeded {
        frame_type: FRAME,
        reason,
    }
}

fn constraint(reason: &'static str) -> ProtocolError {
    ProtocolError::InvalidConstraint {
        frame_type: FRAME,
        reason,
    }
}

impl Sampling {
    /// Checks the sampling ranges the engine enforces.
    ///
    /// # Errors
    ///
    /// Returns an invalid-sampling error naming the first rule broken.
    pub fn validate(&self) -> Result<(), ProtocolError> {
        let temperature_valid = self.temperature == 0.0
            || (self.temperature.is_finite() && self.temperature >= f32::MIN_POSITIVE);
        let top_p_valid = self.top_p > 0.0 && self.top_p <= 1.0;
        let min_p_valid = (0.0..=1.0).contains(&self.min_p);
        if !temperature_valid || !top_p_valid || !min_p_valid {
            return Err(ProtocolError::InvalidSampling {
                reason: "temperature must be 0 or at least FLT_MIN, top_p in (0,1] and min_p in [0,1]",
            });
        }
        let penalties_valid = (-2.0..=2.0).contains(&self.presence_penalty)
            && (-2.0..=2.0).contains(&self.frequency_penalty)
            && self.repetition_penalty.is_finite()
            && self.repetition_penalty > 0.0;
        if !penalties_valid {
            return Err(ProtocolError::InvalidSampling {
                reason: "presence and frequency penalties must be in [-2,2] and the repetition penalty positive",
            });
        }
        Ok(())
    }

    /// Returns whether this is greedy selection with nothing changing the logits.
    #[must_use]
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

impl RequestFrame {
    /// Returns whether this is a score request (it carries option tokens).
    #[must_use]
    pub fn is_scoring(&self) -> bool {
        !self.score_tokens.is_empty()
    }

    /// Applies the request rules of the protocol.
    ///
    /// What only the engine knows (vocabulary, context window, vision support
    /// and the image patch side) is checked by the engine at submission.
    ///
    /// # Errors
    ///
    /// Returns the first rule broken, with the engine's issue code for it.
    pub fn validate(&self) -> Result<(), ProtocolError> {
        self.validate_identity()?;
        self.validate_sizes()?;
        self.validate_layout()?;
        self.validate_sampling()?;
        self.validate_thinking()?;
        self.validate_flags()
    }

    fn validate_identity(&self) -> Result<(), ProtocolError> {
        if self.request_id == 0 {
            return Err(ProtocolError::InvalidRequestId { frame_type: FRAME });
        }
        if self.flags & !REQUEST_FLAG_MASK != 0 {
            return Err(ProtocolError::InvalidEnumValue {
                frame_type: FRAME,
                field: "flags",
                value: self.flags,
            });
        }
        if self.absolute_deadline_unix_micros == 0 || self.remaining_deadline_micros == 0 {
            return Err(ProtocolError::InvalidDeadline);
        }
        Ok(())
    }

    fn validate_sizes(&self) -> Result<(), ProtocolError> {
        if self.is_scoring() {
            if self.max_output_tokens != 0 {
                return Err(count("score requests must not produce output tokens"));
            }
        } else if self.max_output_tokens == 0 || self.max_output_tokens > MAX_OUTPUT_TOKENS {
            return Err(limit("max output tokens must be in [1, 2^20]"));
        }
        if self.prompt_tokens.is_empty() || self.prompt_tokens.len() > MAX_PROMPT_TOKENS as usize {
            return Err(limit("prompt token count must be in [1, 2^20]"));
        }
        if self.image_spans.len() > MAX_IMAGE_SPANS as usize {
            return Err(limit("image span count exceeds its limit"));
        }
        Ok(())
    }

    fn validate_layout(&self) -> Result<(), ProtocolError> {
        self.validate_image_spans()?;
        let prompt_len = self.prompt_tokens.len() as u64;
        if u64::from(self.generation_prompt_tokens) >= prompt_len {
            return Err(count("generation prompt must leave a prompt token"));
        }
        if u64::from(self.head_tokens) >= prompt_len {
            return Err(count("head must leave a prompt token"));
        }
        if !self.is_scoring() {
            return Ok(());
        }
        if !self.image_spans.is_empty() {
            return Err(count("score requests are text-only"));
        }
        let fewest = MIN_SCORE_TOKENS as usize;
        let most = MAX_SCORE_TOKENS as usize;
        if !(fewest..=most).contains(&self.score_tokens.len()) {
            return Err(count("score option count must be in [2, 255]"));
        }
        let mut sorted = self.score_tokens.clone();
        sorted.sort_unstable();
        if sorted.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(count("score option token ids must be distinct"));
        }
        Ok(())
    }

    fn validate_image_spans(&self) -> Result<(), ProtocolError> {
        let prompt_len = self.prompt_tokens.len() as u64;
        let mut previous_end = 0u64;
        for span in &self.image_spans {
            let height = u64::from(span.grid_height);
            let width = u64::from(span.grid_width);
            let odd = (height | width) & 1 == 1;
            if height < 2 || width < 2 || odd || height * width > u64::from(MAX_IMAGE_PATCHES) {
                return Err(count(
                    "image grid must be even-sided and within the patch limit",
                ));
            }
            if u64::from(span.tokens) != (height / 2) * (width / 2) {
                return Err(count("image span tokens must equal the merged grid size"));
            }
            let offset = u64::from(span.offset);
            let end = offset + u64::from(span.tokens);
            if offset < previous_end || end > prompt_len {
                return Err(count(
                    "image spans must be sorted, non-overlapping runs inside the prompt",
                ));
            }
            previous_end = end;
        }
        Ok(())
    }

    fn validate_sampling(&self) -> Result<(), ProtocolError> {
        self.sampling.validate()?;
        if self.is_scoring() && !self.sampling.is_neutral() {
            return Err(ProtocolError::InvalidSampling {
                reason: "score requests require greedy default sampling",
            });
        }
        Ok(())
    }

    fn validate_thinking(&self) -> Result<(), ProtocolError> {
        let Some(budget) = &self.thinking_budget else {
            return Ok(());
        };
        if self.is_scoring() {
            return Err(count("score requests take no thinking budget"));
        }
        if budget.tokens == NO_THINKING_BUDGET {
            return Err(count("thinking budget tokens must be below 0xFFFFFFFF"));
        }
        let Some((last, earlier)) = budget.end.split_last() else {
            return Err(count("thinking end token count must be in [1, 64]"));
        };
        if budget.end.len() > MAX_THINKING_END_TOKENS as usize {
            return Err(count("thinking end token count must be in [1, 64]"));
        }
        if budget.start.len() > MAX_THINKING_START_TOKENS as usize {
            return Err(count("thinking start token count exceeds its limit"));
        }
        if earlier
            .iter()
            .any(|token| token == last || *token == budget.also_ends)
        {
            return Err(count("only the last thinking end token may end thinking"));
        }
        Ok(())
    }

    fn validate_flags(&self) -> Result<(), ProtocolError> {
        let scoring = self.is_scoring();
        let constrained = self.constraint != ConstraintMode::None;
        if scoring && constrained {
            return Err(constraint("score requests cannot carry a constraint"));
        }
        if self.flags & FLAG_IGNORE_END_OF_SEQUENCE != 0 && (scoring || constrained) {
            return Err(constraint(
                "only unconstrained generation can ignore end-of-sequence",
            ));
        }
        if self.flags & FLAG_STRICT_THINKING != 0
            && (scoring || constrained || self.thinking_budget.is_none())
        {
            return Err(constraint(
                "only unconstrained generation with a thinking budget can think strictly",
            ));
        }
        let has_start = self
            .thinking_budget
            .as_ref()
            .is_some_and(|budget| !budget.start.is_empty());
        if self.flags & FLAG_THINKING_RETURNS != 0 && !has_start {
            return Err(count(
                "only a thinking budget with a start can open thinking again",
            ));
        }
        Ok(())
    }
}
