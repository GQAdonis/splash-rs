//! Project committed Qwen4 tokens exactly once. The same events that a
//! streaming caller receives also feed the complete-response accumulator.

use std::borrow::Cow;
use std::fmt;

use crate::call_parser::CallParser;
use crate::output::invalid;
use crate::sampling::random_u64;
use crate::stop::{Piece, StopMatcher};
use crate::{
    ChatError, ModelFiles, Output, OutputCollector, OutputDelta, OutputFinish,
    PreparedConversation, StreamDecoder, ToolPolicy,
};

const CALL: &str = "<tool_call>";
const END_CALL: &str = "</tool_call>";
const END_THINK: &str = "</think>";
const FUNCTION: &str = "\n<function=";

/// Whether an answer outside tool calls is plain text or a JSON document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputMode {
    /// Ordinary chat, with optional tools.
    Chat,
    /// A response format applies. XML inside the JSON is data.
    Structured,
}

/// End observed by the host. Errors and cancellations must drop the projector
/// instead of finalizing it as a successful generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenerationEnd {
    /// Model or grammar finished naturally.
    Natural,
    /// Token budget exhausted.
    Length,
    /// An explicit stop was requested.
    Stopped,
}

/// Text and calls, plus provenance needed for validation and usage reporting.
#[derive(Debug)]
pub struct ProjectionEnd {
    /// Publish these remaining events before the terminal reason.
    pub final_deltas: Vec<OutputDelta>,
    /// The complete response, including the final events.
    pub output: Output,
    /// Input to finalization before wire finish mapping.
    pub end: GenerationEnd,
    /// Tokens from the reasoning span, excluding the closing delimiter.
    pub reasoning_tokens: u32,
    /// Whether generation ended before closing the reasoning span.
    pub reasoning_open: bool,
    /// Whether the requested text stop was observed.
    pub matched_stop: bool,
    /// Whether a limit or stop interrupted a call.
    pub cut_in_call: bool,
}

impl ProjectionEnd {
    /// Only naturally completed answers without tool calls can establish
    /// response-schema validity. A wire stop alone is insufficient.
    #[must_use]
    pub fn natural_answer(&self) -> bool {
        self.end == GenerationEnd::Natural
            && !self.matched_stop
            && !self.cut_in_call
            && self.output.finish == OutputFinish::Stop
    }
}

/// One request's token decoder, stop search and channel state.
pub struct OutputProjector {
    decoder: StreamDecoder,
    stops: StopMatcher,
    channels: Channels,
    collector: OutputCollector,
    tokens: u32,
}

impl fmt::Debug for OutputProjector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutputProjector")
            .field("tokens", &self.tokens)
            .field("calls", &self.channels.completed)
            .field("matched_stop", &self.stops.matched)
            .finish_non_exhaustive()
    }
}

impl ModelFiles {
    /// Start projection for a prepared Qwen4 conversation. Feed only committed
    /// tokens from that request, excluding prompt and native stop tokens.
    #[must_use]
    pub fn output_projector(
        &self,
        prepared: &PreparedConversation,
        mode: OutputMode,
    ) -> OutputProjector {
        OutputProjector {
            decoder: self.stream_decoder(),
            stops: StopMatcher::new(&prepared.stop),
            channels: Channels::new(prepared, mode),
            collector: OutputCollector::default(),
            tokens: 0,
        }
    }
}

impl OutputProjector {
    /// Project one delivery of committed tokens. A complete-response host
    /// may discard the returned deltas and use [`Self::finish`].
    ///
    /// # Errors
    /// Discard this projector on a decode, layout or policy error.
    pub fn push(&mut self, ids: &[u32]) -> Result<Vec<OutputDelta>, ChatError> {
        self.push_observed(ids, |_, _| {})
    }

    /// Observe decoded segments immediately before stop search and channel
    /// projection. The zero-based position is the last token of the segment.
    /// The observer must keep text in memory only and never log it.
    ///
    /// # Errors
    /// As for [`Self::push`].
    pub fn push_observed(
        &mut self,
        ids: &[u32],
        mut observe: impl FnMut(u32, &str),
    ) -> Result<Vec<OutputDelta>, ChatError> {
        let mut events = Vec::new();
        for &id in ids {
            if self.stops.matched {
                break;
            }
            let position = self.tokens;
            self.tokens = self.tokens.checked_add(1).ok_or(ChatError::Decode)?;
            let control = match id {
                248058 => Some(CALL),
                248059 => Some(END_CALL),
                248068 => Some("<think>"),
                248069 => Some(END_THINK),
                _ => None,
            };
            let text = if let Some(tag) = control {
                let pending = self.decoder.end_run()?;
                if !pending.is_empty() {
                    let previous = position.saturating_sub(1);
                    observe(previous, &pending);
                    self.send(Piece { position: previous, text: Cow::Owned(pending) }, &mut events)?;
                    if self.stops.matched {
                        break;
                    }
                }
                Cow::Borrowed(tag)
            } else {
                Cow::Owned(self.decoder.push(std::slice::from_ref(&id))?)
            };
            if !text.is_empty() {
                observe(position, &text);
                self.send(Piece { position, text }, &mut events)?;
            }
        }
        for event in &events {
            self.collector.push(event)?;
        }
        Ok(events)
    }

    fn send(&mut self, piece: Piece, events: &mut Vec<OutputDelta>) -> Result<(), ChatError> {
        self.stops.push(piece, |ready| self.channels.put(ready, events))
    }

    /// Once true, the host should ask the engine to stop and wait for Done.
    #[must_use]
    pub fn matched_stop(&self) -> bool {
        self.stops.matched
    }

    /// Flush decoding and consume the projector once the host has observed Done.
    ///
    /// # Errors
    /// Refuses an unclosed natural invocation or a missing required call.
    pub fn finish(mut self, end: GenerationEnd) -> Result<ProjectionEnd, ChatError> {
        let mut final_deltas = Vec::new();
        let last = Piece {
            position: self.tokens.saturating_sub(1),
            text: Cow::Owned(self.decoder.finish()),
        };
        self.stops.push(last, |piece| self.channels.put(piece, &mut final_deltas))?;
        let matched_stop = self.stops.matched;
        for piece in self.stops.finish() {
            self.channels.put(piece, &mut final_deltas)?;
        }
        let channels = &mut self.channels;
        let interrupted = matched_stop || end != GenerationEnd::Natural;
        let cut_in_call = interrupted && (channels.call.is_some() || channels.opening.is_some());
        if !interrupted {
            channels.flush_opening(&mut final_deltas);
            if channels.call.is_some() {
                return Err(invalid("unclosed invocation at natural completion"));
            }
            if channels.policy.required() && channels.completed == 0 {
                return Err(invalid("missing required invocation"));
            }
        }
        if channels.completed == 0 && !cut_in_call && !channels.whitespace.is_empty() {
            final_deltas.push(OutputDelta::Content(std::mem::take(&mut channels.whitespace)));
        }
        for event in &final_deltas {
            self.collector.push(event)?;
        }
        let output = if end == GenerationEnd::Length {
            self.collector.finish(OutputFinish::Length)?
        } else if cut_in_call {
            self.collector.interrupted()?
        } else if channels.completed != 0 {
            self.collector.finish(OutputFinish::ToolCalls)?
        } else {
            self.collector.finish(OutputFinish::Stop)?
        };
        let reasoning_tokens = channels.reasoning_end.unwrap_or(self.tokens);
        Ok(ProjectionEnd {
            final_deltas,
            output,
            end,
            reasoning_tokens,
            reasoning_open: channels.reasoning_end.is_none(),
            matched_stop,
            cut_in_call,
        })
    }
}

struct Opening {
    position: u32,
    prefix: String,
}

struct Channels {
    policy: ToolPolicy,
    request_id: u64,
    reasoning_end: Option<u32>,
    separator: bool,
    structured: bool,
    json_started: bool,
    opening: Option<Opening>,
    call: Option<CallParser>,
    closing: bool,
    completed: usize,
    whitespace: String,
    visible: bool,
    emitted: bool,
}

impl Channels {
    fn new(prepared: &PreparedConversation, mode: OutputMode) -> Self {
        Self {
            policy: prepared.policy.clone(),
            request_id: random_u64(),
            reasoning_end: (!prepared.thinking).then_some(0),
            separator: false,
            structured: prepared.constraints.structured() || mode == OutputMode::Structured,
            json_started: false,
            opening: None,
            call: None,
            closing: false,
            completed: 0,
            whitespace: String::new(),
            visible: prepared.policy.declarations().is_empty(),
            emitted: false,
        }
    }

    fn put(&mut self, piece: Piece, events: &mut Vec<OutputDelta>) -> Result<(), ChatError> {
        let native = matches!(&piece.text, Cow::Borrowed(_));
        let mut text = piece.text.as_ref();
        if self.json_started {
            self.text(text, events);
            return Ok(());
        }
        if self.call.is_some() {
            let close = native && text == END_CALL;
            return self.body(if close { "" } else { text }, close, events);
        }
        if self.closing {
            if native && text == END_CALL {
                self.closing = false;
                self.whitespace.clear();
                return Ok(());
            }
            if !text.trim().is_empty() {
                self.closing = false;
            }
        }
        if let Some(opening) = self.opening.as_mut() {
            if !native {
                let needed = FUNCTION
                    .strip_prefix(opening.prefix.as_str())
                    .ok_or(ChatError::DecodeDiverged)?;
                if let Some(rest) = text.strip_prefix(needed) {
                    self.reasoning_end.get_or_insert(opening.position);
                    self.opening = None;
                    self.structured = false;
                    self.call = Some(CallParser::new(self.completed, self.request_id));
                    if !self.emitted {
                        self.whitespace.clear();
                    }
                    return self.body(rest, false, events);
                }
                if needed.starts_with(text) {
                    opening.prefix.push_str(text);
                    return Ok(());
                }
            }
            self.flush_opening(events);
        }
        if native && text == END_THINK {
            if self.reasoning_end.is_none() {
                self.reasoning_end = Some(piece.position);
                self.separator = true;
            }
            return Ok(());
        }
        if self.separator {
            text = text.trim_start_matches('\n');
            if text.is_empty() {
                return Ok(());
            }
            self.separator = false;
        }
        if native && text == CALL && self.policy.allowed().next().is_some() {
            self.opening = Some(Opening { position: piece.position, prefix: String::new() });
            return Ok(());
        }
        if self.reasoning_end.is_some() && self.structured && !text.trim().is_empty() {
            self.json_started = true;
        }
        self.text(text, events);
        Ok(())
    }

    fn body(
        &mut self,
        text: &str,
        close: bool,
        events: &mut Vec<OutputDelta>,
    ) -> Result<(), ChatError> {
        let call = self.call.as_mut().ok_or(ChatError::DecodeDiverged)?;
        if let Some(rest) = call.push(text, close, &self.policy, events)? {
            self.call = None;
            self.completed += 1;
            self.visible = false;
            self.closing = !close && rest.trim().is_empty();
            self.text(&rest, events);
        }
        Ok(())
    }

    fn flush_opening(&mut self, events: &mut Vec<OutputDelta>) {
        if let Some(opening) = self.opening.take() {
            self.text(CALL, events);
            self.text(&opening.prefix, events);
        }
    }

    fn text(&mut self, text: &str, events: &mut Vec<OutputDelta>) {
        if text.is_empty() {
            return;
        }
        if self.reasoning_end.is_none() {
            events.push(OutputDelta::Reasoning(text.to_owned()));
        } else if !self.visible && text.trim().is_empty() {
            self.whitespace.push_str(text);
        } else {
            self.visible = true;
            self.emitted = true;
            self.whitespace.push_str(text);
            events.push(OutputDelta::Content(std::mem::take(&mut self.whitespace)));
        }
    }
}
