//! One incremental decoder for live Attach streams and trusted recordings.
//! A finish reason is provisional until the terminal marker. An in-band
//! error takes precedence over any pending timings or token counts.

mod timing;

use std::sync::Arc;

use serde::Deserialize;
use splash_chat::{Output, OutputCollector, OutputDelta, OutputFinish};

use self::timing::{Counts, Metrics, WireTimings};
use crate::error::{BUSY_RETRY_SECONDS, Error};
use crate::observation::AttachWitness;
use crate::types::{Completion, Event, FinishReason};

const MAX_LINE_BYTES: usize = 1 << 20;
const STREAM_STATUS: u16 = 200;

#[derive(Deserialize)]
struct Chunk {
    id: Option<String>,
    model: Option<String>,
    created: Option<u64>,
    object: Option<String>,
    choices: Option<Vec<Choice>>,
    usage: Option<Counts>,
    metrics: Option<Metrics>,
    timings: Option<WireTimings>,
    error: Option<WireError>,
}

#[derive(Deserialize)]
struct Choice {
    index: usize,
    delta: Delta,
    finish_reason: Option<FinishReason>,
}

#[derive(Deserialize)]
struct Delta {
    role: Option<String>,
    content: Option<String>,
    reasoning_content: Option<String>,
    tool_calls: Option<Vec<Call>>,
}

#[derive(Deserialize)]
struct Call {
    index: usize,
    id: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    function: Function,
}

#[derive(Deserialize)]
struct Function {
    name: Option<String>,
    arguments: Option<String>,
}

/// The body of a response that is not a success.
#[derive(Deserialize)]
pub(crate) struct ErrorEnvelope {
    /// The error the server describes.
    pub(crate) error: WireError,
}

/// The server's error object.
#[derive(Deserialize)]
pub(crate) struct WireError {
    #[serde(default)]
    message: String,
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    code: Option<String>,
    param: Option<String>,
    prompt_tokens: Option<u32>,
    limit: Option<u32>,
    retry_after_seconds: Option<u32>,
    engine_code: Option<String>,
    retryable: Option<bool>,
}

impl WireError {
    /// The error as the library reports it, with the response's status.
    pub(crate) fn into_error(self, status: u16, retry_after: Option<u32>) -> Error {
        let delay = retry_after.or(self.retry_after_seconds);
        if let Some(code) = self.engine_code {
            return Error::EngineRequest {
                code,
                message: self.message,
                retryable: self.retryable.unwrap_or(false),
                retry_after_seconds: delay.unwrap_or(0),
            };
        }
        let code = self
            .code
            .or_else(|| self.kind.clone())
            .unwrap_or_else(|| "http_error".to_owned());
        // Preserve the response if an older server omitted context counts.
        if let ("context_length_exceeded", Some(prompt_tokens), Some(limit)) =
            (code.as_str(), self.prompt_tokens, self.limit)
        {
            return Error::ContextLength { prompt_tokens, limit };
        }
        match (code.as_str(), self.param) {
            ("frontend_overloaded", _) => Error::EngineBusy {
                retry_after_seconds: delay.filter(|n| *n > 0).unwrap_or(BUSY_RETRY_SECONDS),
            },
            ("engine_recovering", _) => Error::EngineRecovering {
                retry_after_seconds: delay.unwrap_or(1),
            },
            ("engine_failed", _) => Error::EngineFailed {
                reason: "the attached server stopped restarting the engine".to_owned(),
            },
            ("document_unavailable", _) => Error::DocumentUnavailable,
            ("constraint_error", _) => Error::ConstraintFailed,
            ("output_validation_failed", _) => Error::OutputValidationFailed,
            ("model_result_invalid", _) => Error::InvalidOutput,
            ("not_ready", _) => Error::NotReady,
            ("server_shutdown", _) => Error::Stopped,
            ("invalid_request_error", Some(field)) => Error::InvalidRequest {
                field,
                message: self.message,
            },
            ("unsupported_field", Some(field)) => Error::Unsupported { field },
            _ => Error::Remote {
                status,
                kind: self.kind,
                code,
                message: self.message,
            },
        }
    }
}

fn malformed(message: &'static str) -> Error {
    Error::Remote {
        status: STREAM_STATUS,
        kind: None,
        code: "malformed_stream".to_owned(),
        message: message.to_owned(),
    }
}

#[derive(PartialEq)]
struct Identity {
    id: String,
    model: String,
    created: u64,
}

/// The live client always requests usage. A recorded stream can legitimately
/// omit usage, so replay returns the decoded answer without synthesizing counts.
#[derive(Default)]
pub(crate) struct Parser {
    witness: Option<Arc<dyn AttachWitness>>,
    buffer: Vec<u8>,
    identity: Option<Identity>,
    collector: OutputCollector,
    reason: Option<FinishReason>,
    timings: Option<WireTimings>,
    completion: Option<Completion>,
    output: Option<Output>,
    replay: bool,
    explicit_stop: bool,
    finished: bool,
}

impl Parser {
    pub(crate) fn live(explicit_stop: bool, witness: Option<Arc<dyn AttachWitness>>) -> Self {
        Self { explicit_stop, witness, ..Self::default() }
    }

    /// Buffer raw bytes until the line closes. Check even a complete
    /// single-chunk line against the limit before allocating for it.
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Vec<Result<Event, Error>> {
        let mut items = Vec::new();
        for fragment in bytes.split_inclusive(|&byte| byte == b'\n') {
            if self.finished {
                break;
            }
            let body = fragment.strip_suffix(b"\n");
            let piece = body.unwrap_or(fragment);
            if piece.len() > MAX_LINE_BYTES.saturating_sub(self.buffer.len()) {
                self.finished = true;
                items.push(Err(malformed("an event line is too long")));
                break;
            }
            self.buffer.extend_from_slice(piece);
            if body.is_none() {
                continue;
            }
            let mut line = std::mem::take(&mut self.buffer);
            let result = self.line(line.strip_suffix(b"\r").unwrap_or(&line), &mut items);
            line.clear();
            self.buffer = line;
            if let Err(error) = result {
                self.finished = true;
                items.push(Err(error));
                break;
            }
        }
        items
    }

    fn line(&mut self, line: &[u8], items: &mut Vec<Result<Event, Error>>) -> Result<(), Error> {
        let Some(payload) = line.strip_prefix(b"data:") else {
            return Ok(());
        };
        let payload = payload.strip_prefix(b" ").unwrap_or(payload);
        if payload == b"[DONE]" {
            return self.end(items);
        }
        // A serde error can quote private data. Keep only our own category.
        let chunk: Chunk = serde_json::from_slice(payload)
            .map_err(|_| malformed("invalid chat completion chunk"))?;
        if let Some(error) = chunk.error {
            if let Some(witness) = &self.witness {
                witness.error_body(true, payload);
            }
            return Err(error.into_error(STREAM_STATUS, None));
        }
        let (Some(id), Some(model), Some(created), Some(choices)) =
            (chunk.id, chunk.model, chunk.created, chunk.choices)
        else {
            return Err(malformed("missing reply identity or choices"));
        };
        if id.is_empty() || chunk.object.as_deref() != Some("chat.completion.chunk") {
            return Err(malformed("invalid reply identity"));
        }
        let identity = Identity { id, model, created };
        let start = self.identity.is_none();
        if self.identity.as_ref().is_some_and(|prior| *prior != identity) {
            return Err(malformed("reply identity changed"));
        }
        if start {
            self.identity = Some(identity);
        }
        if let Some(usage) = chunk.usage {
            let Some(finish_reason) = self.reason else {
                return Err(malformed("usage arrived before finish"));
            };
            if !choices.is_empty() || self.completion.is_some()
                || (self.timings.is_some() && chunk.timings.is_some())
            {
                return Err(malformed("unexpected or repeated usage or timings"));
            }
            let timings = self.timings.take().or(chunk.timings)
                .ok_or_else(|| malformed("missing finish timings"))?;
            let (usage, timings) = timings.join(usage, chunk.metrics)?;
            self.completion = Some(Completion { finish_reason, usage, timings });
            return Ok(());
        }
        if self.reason.is_some() || choices.len() != 1 {
            return Err(malformed("invalid choices or data after finish"));
        }
        let choice = choices.into_iter().next().ok_or_else(|| malformed("missing choice"))?;
        if choice.index != 0 || (chunk.timings.is_some() && choice.finish_reason.is_none()) {
            return Err(malformed("invalid choice index or early timings"));
        }
        let delta = choice.delta;
        if start {
            if delta.role.as_deref() != Some("assistant")
                || delta.content.as_deref() != Some("")
                || delta.reasoning_content.is_some()
                || delta.tool_calls.is_some()
                || choice.finish_reason.is_some()
            {
                return Err(malformed("missing initial assistant event"));
            }
            return Ok(());
        }
        if delta.role.is_some() {
            return Err(malformed("duplicate assistant event"));
        }
        if let Some(text) = delta.reasoning_content.filter(|text| !text.is_empty()) {
            self.emit(OutputDelta::Reasoning(text), items)?;
        }
        if let Some(text) = delta.content.filter(|text| !text.is_empty()) {
            self.emit(OutputDelta::Content(text), items)?;
        }
        for call in delta.tool_calls.into_iter().flatten() {
            let index = call.index;
            match (call.id, call.kind.as_deref(), call.function.name) {
                (Some(id), Some("function"), Some(name)) => {
                    self.emit(OutputDelta::ToolStart { index, id, name }, items)?;
                }
                (None, None, None) if call.function.arguments.is_some() => {}
                _ => return Err(malformed("inconsistent call identity")),
            }
            if let Some(fragment) = call.function.arguments.filter(|text| !text.is_empty()) {
                self.emit(OutputDelta::ToolArguments { index, fragment }, items)?;
            }
        }
        self.reason = choice.finish_reason;
        self.timings = chunk.timings;
        Ok(())
    }

    fn emit(&mut self, delta: OutputDelta, items: &mut Vec<Result<Event, Error>>) -> Result<(), Error> {
        // Validate the call stream even for clients which never collect it.
        // Ordinary streamed text need not be retained a second time.
        if self.replay || matches!(delta, OutputDelta::ToolStart { .. } | OutputDelta::ToolArguments { .. }) {
            self.collector.push(&delta).map_err(|_| Error::InvalidOutput)?;
        }
        items.push(Ok(Event::from(delta)));
        Ok(())
    }

    fn end(&mut self, items: &mut Vec<Result<Event, Error>>) -> Result<(), Error> {
        let reason = self.reason.ok_or_else(|| malformed("missing finish reason"))?;
        if self.completion.is_none() {
            if !self.replay {
                return Err(malformed("missing usage chunk"));
            }
            if self.timings.is_none() {
                return Err(malformed("missing finish timings"));
            }
        }
        let finish = match reason {
            FinishReason::ToolCalls => OutputFinish::ToolCalls,
            FinishReason::Stop if !self.explicit_stop => OutputFinish::Stop,
            FinishReason::Cancelled if self.replay => return Err(Error::Stopped),
            // Partial invocations are never executable on an interruption.
            FinishReason::Stop | FinishReason::Length | FinishReason::Cancelled => OutputFinish::Length,
        };
        let output = std::mem::take(&mut self.collector)
            .finish(finish)
            .map_err(|_| Error::InvalidOutput)?;
        if self.replay {
            self.output = Some(output);
        }
        if let Some(completion) = self.completion.take() {
            items.push(Ok(Event::Done(completion)));
        }
        self.finished = true;
        Ok(())
    }
}

/// Decode one recorded Chat Completions stream with the production Attach
/// decoder. Chunks may end inside a UTF-8 scalar. This synchronous operation
/// should run on a blocking worker. Keep inputs and output private.
///
/// # Errors
///
/// Rejects wire errors, malformed or incomplete streams and ambiguous calls.
/// Recordings may omit the optional usage chunk. No counts are invented.
pub fn decode_attach_output<'a>(
    chunks: impl IntoIterator<Item = &'a [u8]>,
) -> Result<crate::DecodedOutput, Error> {
    let mut parser = Parser { replay: true, ..Parser::default() };
    for chunk in chunks {
        for item in parser.feed(chunk) {
            item?;
        }
    }
    parser.output.ok_or_else(|| malformed("stream closed before the terminal marker"))
}
