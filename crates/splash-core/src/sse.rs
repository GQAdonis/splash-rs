//! The server's streamed chat completion, read as it arrives.
//!
//! The stream is `text/event-stream`. Each event is one line
//! `data: <json>` followed by a blank line; the JSON is a
//! `chat.completion.chunk`, or an object with an `error`. The chunk that holds
//! `usage` ends the reply, and `data: [DONE]` ends the stream.

use serde::Deserialize;

use crate::error::{BUSY_RETRY_SECONDS, Error};
use crate::types::{Completion, Event, FinishReason, Timings, Usage};

/// The most bytes one event line may hold. A server that sends more is not
/// speaking this protocol, and its line is not kept.
const MAX_LINE_BYTES: usize = 1 << 20;
/// The payload that ends the stream.
const DONE: &[u8] = b"[DONE]";
/// The status reported for an error sent inside a stream that began with 200.
const STREAM_STATUS: u16 = 200;

/// One `data:` payload.
#[derive(Deserialize)]
struct Chunk {
    #[serde(default)]
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Option<Usage>,
    #[serde(default)]
    timings: Option<Timings>,
    #[serde(default)]
    error: Option<WireError>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    delta: Option<Delta>,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Delta {
    #[serde(default)]
    content: Option<String>,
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
            .or(self.kind)
            .unwrap_or_else(|| "http_error".to_owned());
        // Preserve the response if an older server omitted context counts.
        if let ("context_length_exceeded", Some(prompt_tokens), Some(limit)) =
            (code.as_str(), self.prompt_tokens, self.limit)
        {
            return Error::ContextLength { prompt_tokens, limit };
        }
        match (code.as_str(), self.param) {
            ("frontend_overloaded", _) => Error::EngineBusy {
                retry_after_seconds: delay.unwrap_or(BUSY_RETRY_SECONDS),
            },
            ("engine_recovering", _) => Error::EngineRecovering {
                retry_after_seconds: delay.unwrap_or(1),
            },
            ("engine_failed", _) => Error::EngineFailed {
                reason: "the attached server stopped restarting the engine".to_owned(),
            },
            ("not_ready", _) => Error::NotReady,
            ("server_shutdown", _) => Error::Stopped,
            ("invalid_request_error", Some(field)) => Error::InvalidRequest {
                field,
                message: self.message,
            },
            ("unsupported_field", Some(field)) => Error::Unsupported { field },
            _ => Error::Remote {
                status,
                code,
                message: self.message,
            },
        }
    }
}

/// Splits the response body into lines and turns each event into what the
/// chat stream yields. After the reply's last item it yields nothing more.
#[derive(Default)]
pub(crate) struct Parser {
    buffer: Vec<u8>,
    finish_reason: Option<FinishReason>,
    finished: bool,
}

impl Parser {
    /// Takes the next bytes of the body and returns the items they complete.
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> Vec<Result<Event, Error>> {
        let mut items = Vec::new();
        if self.finished {
            return items;
        }
        self.buffer.extend_from_slice(bytes);
        while let Some(end) = self.buffer.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = self.buffer.drain(..=end).collect();
            self.line(trim_line_end(&line), &mut items);
            if self.finished {
                self.buffer = Vec::new();
                return items;
            }
        }
        if self.buffer.len() > MAX_LINE_BYTES {
            self.fail(&mut items, "an event line is too long");
            self.buffer = Vec::new();
        }
        items
    }

    fn line(&mut self, line: &[u8], items: &mut Vec<Result<Event, Error>>) {
        let Some(payload) = line.strip_prefix(b"data:") else {
            // Blank lines, comments and other fields carry nothing this reads.
            return;
        };
        let payload = payload.strip_prefix(b" ").unwrap_or(payload);
        if payload == DONE {
            self.fail(items, "the stream ended without a usage chunk");
            return;
        }
        // The parser's own message may quote the payload, so it is not kept.
        let Ok(chunk) = serde_json::from_slice::<Chunk>(payload) else {
            self.fail(items, "an event was not a chat completion chunk");
            return;
        };
        if let Some(error) = chunk.error {
            items.push(Err(error.into_error(STREAM_STATUS, None)));
            self.finished = true;
            return;
        }
        for choice in chunk.choices {
            let content = choice.delta.and_then(|delta| delta.content);
            if let Some(text) = content.filter(|text| !text.is_empty()) {
                items.push(Ok(Event::Content(text)));
            }
            if let Some(name) = choice.finish_reason {
                let Some(reason) = finish_reason(&name) else {
                    self.fail(items, "an event named an unknown finish reason");
                    return;
                };
                self.finish_reason = Some(reason);
            }
        }
        if let Some(usage) = chunk.usage {
            let Some(finish_reason) = self.finish_reason else {
                self.fail(items, "usage arrived before a finish reason");
                return;
            };
            items.push(Ok(Event::Done(Completion {
                finish_reason,
                usage,
                timings: chunk.timings.unwrap_or_default(),
            })));
            self.finished = true;
        }
    }

    fn fail(&mut self, items: &mut Vec<Result<Event, Error>>, message: &str) {
        items.push(Err(Error::Remote {
            status: STREAM_STATUS,
            code: "malformed_stream".to_owned(),
            message: message.to_owned(),
        }));
        self.finished = true;
    }
}

/// The line without its line feed and the carriage return before it.
fn trim_line_end(line: &[u8]) -> &[u8] {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    line.strip_suffix(b"\r").unwrap_or(line)
}

fn finish_reason(name: &str) -> Option<FinishReason> {
    match name {
        "stop" => Some(FinishReason::Stop),
        "length" => Some(FinishReason::Length),
        "cancelled" => Some(FinishReason::Cancelled),
        _ => None,
    }
}
