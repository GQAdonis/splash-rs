//! One pending request: where its events go and the order they must keep.
//!
//! The rules follow `RuntimeCall` in upstream's `server/runtime.py`
//! (`_record_start`, `_record_tokens`, `_check_done`). An event that breaks
//! one means the engine's output is no longer trusted.

use splash_protocol::{DoneEvent, FinishReason, TokensEvent};
use tokio::time::Instant;

use crate::budgets::END_ACKNOWLEDGEMENT;
use crate::error::EngineError;
use crate::masks::Masks;
use crate::observation::Observer;
use crate::pixels::Pixels;
use crate::rejection::RejectionSink;
use crate::request::{RequestEvent, Retention};
use crate::stream::Producer;

/// The rule an event broke; static text, never content.
pub(crate) type Violation = &'static str;

/// A request the engine has not ended yet.
pub(crate) struct Route {
    pub(crate) masks: Option<Masks>,
    pub(crate) pixels: Option<Pixels>,
    pub(crate) observer: Observer,
    pub(crate) rejection: Option<RejectionSink>,
    /// A local provider failure takes precedence over its native Cancel ack.
    pub(crate) provider_error: Option<EngineError>,
    producer: Producer,
    prompt_tokens: usize,
    max_output_tokens: u32,
    started: bool,
    /// Output tokens delivered so far.
    streamed: u32,
    /// When a Cancel or Stop that was sent must have been answered.
    end_deadline: Option<Instant>,
    /// Last field so route-owned resources drop before the host charge.
    pub(crate) retention: Retention,
}

impl Route {
    pub(crate) fn new(
        producer: Producer,
        prompt_tokens: usize,
        max_output_tokens: u32,
        masks: Option<Masks>,
        pixels: Option<Pixels>,
        (observer, rejection): (Observer, Option<RejectionSink>),
        retention: Retention,
    ) -> Self {
        Self {
            masks,
            pixels,
            observer,
            rejection,
            provider_error: None,
            producer,
            prompt_tokens,
            max_output_tokens,
            started: false,
            streamed: 0,
            end_deadline: None,
            retention,
        }
    }

    /// Records the engine's Start and passes it on.
    pub(crate) fn on_start(&mut self, matched_prompt_tokens: u32) -> Result<(), Violation> {
        if self.started {
            return Err("a second Start arrived for one request");
        }
        self.started = true;
        self.producer.push(RequestEvent::Started {
            matched_prompt_tokens,
        });
        Ok(())
    }

    /// Checks that a token batch continues the stream and passes it on.
    pub(crate) fn on_tokens(&mut self, event: TokensEvent) -> Result<(), Violation> {
        if !self.started {
            return Err("tokens arrived before Start");
        }
        if event.sequence_offset != self.streamed {
            return Err("a token batch does not continue where the last one ended");
        }
        let streamed = u32::try_from(event.tokens.len())
            .ok()
            .and_then(|count| self.streamed.checked_add(count))
            .filter(|streamed| *streamed <= self.max_output_tokens)
            .ok_or("the engine sent more tokens than the request allows")?;
        self.streamed = streamed;
        if let Some(masks) = &mut self.masks {
            masks.commit(&event.tokens);
        }
        self.producer.push(RequestEvent::Tokens(event.tokens));
        Ok(())
    }

    /// Checks a Done against what was requested and streamed.
    pub(crate) fn check_done(&self, done: &DoneEvent) -> Result<(), Violation> {
        if usize::try_from(done.prompt_tokens).ok() != Some(self.prompt_tokens) {
            return Err("Done's prompt count does not match the request");
        }
        if done.completion_tokens != self.streamed {
            return Err("Done's completion count does not match the tokens streamed");
        }
        let cancelled_unstarted = self.end_deadline.is_some()
            && done.reason == FinishReason::Cancelled
            && self.streamed == 0;
        if !self.started && !cancelled_unstarted {
            return Err("Done arrived before Start");
        }
        // Only a bound of the engine's own ends a request with Length short of
        // its maximum.
        let length_is_wrong = if done.bounded {
            self.streamed >= self.max_output_tokens
        } else {
            self.streamed != self.max_output_tokens
        };
        if done.reason == FinishReason::Length && length_is_wrong {
            return Err("a length-finished Done does not match the request's maximum");
        }
        if !done.option_logits.is_empty() {
            return Err("Done returned option logits for a generation request");
        }
        Ok(())
    }

    /// Notes that a Cancel or Stop is being sent. Returns `false` when one
    /// was sent before, in which case nothing more is sent.
    pub(crate) fn request_end(&mut self, now: Instant) -> bool {
        if self.end_deadline.is_some() {
            return false;
        }
        self.end_deadline = Some(now + END_ACKNOWLEDGEMENT);
        self.masks = None;
        self.pixels = None;
        true
    }

    /// When the engine must have ended the request, once its end was asked for.
    pub(crate) fn end_deadline(&self) -> Option<Instant> {
        self.end_deadline
    }

    /// Output tokens delivered so far.
    pub(crate) fn streamed(&self) -> u32 {
        self.streamed
    }

    /// Ends the request's stream with its terminal event.
    pub(crate) fn finish(mut self, terminal: RequestEvent) {
        self.masks = None;
        self.pixels = None;
        let terminal = self.provider_error.map_or(terminal, RequestEvent::Failed);
        self.producer.finish(terminal);
    }
}
