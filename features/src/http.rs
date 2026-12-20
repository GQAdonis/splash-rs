//! An HTTP client for the server's API that reduces what it reads to counts
//! and state names. Generated text is counted as it arrives and dropped.

use std::net::SocketAddr;
use std::time::Duration;

use serde_json::{Value, json};

use crate::error::SupportError;

/// The request text the scenarios send. It asks for more output than any
/// scenario waits for.
pub const PROMPT: &str =
    "Write the whole numbers from 1 to 5000 in English words, one per line, and do not stop early.";
/// How long the client waits for a connection.
const CONNECT_LIMIT: Duration = Duration::from_secs(10);
/// How long the client waits for the next piece of a stream.
const CHUNK_LIMIT: Duration = Duration::from_secs(180);
/// How long a status or readiness request may take.
const PROBE_LIMIT: Duration = Duration::from_secs(10);
/// How long a whole, unstreamed completion may take.
const COMPLETION_LIMIT: Duration = Duration::from_secs(600);

/// Token counts and timings as a response reports them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Measured {
    /// Prompt tokens.
    pub prompt_tokens: Option<u64>,
    /// Generated tokens.
    pub completion_tokens: Option<u64>,
    /// Prefill time in microseconds.
    pub prefill_micros: Option<u64>,
    /// Decode time in microseconds.
    pub decode_micros: Option<u64>,
    /// Wall time in microseconds.
    pub wall_micros: Option<u64>,
}

/// How a streamed read stopped, other than by the server ending the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interruption {
    /// The connection failed while reading.
    Transport,
    /// No piece arrived in time.
    Stalled,
}

/// What one streamed chat completion carried.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StreamSummary {
    /// The HTTP status.
    pub http_status: u16,
    /// Events that carried generated text.
    pub content_chunks: usize,
    /// The finish reason of the last choice event that had one.
    pub finish_reason: Option<String>,
    /// `[DONE]` events seen.
    pub done_markers: usize,
    /// Events that came after the first `[DONE]`.
    pub events_after_done: usize,
    /// The code of an error event, or of an error body.
    pub error_code: Option<String>,
    /// Usage and timings, where an event carried them.
    pub measured: Measured,
    /// Events that were not JSON and not `[DONE]`.
    pub malformed_events: usize,
    /// Why reading stopped early, if it did.
    pub interruption: Option<Interruption>,
}

impl StreamSummary {
    /// A control that relies on a successful stream must distinguish normal
    /// completion from a short read, an error envelope or broken framing.
    #[must_use]
    pub fn completed(&self) -> bool {
        self.http_status == 200
            && self.error_code.is_none()
            && self.interruption.is_none()
            && self.malformed_events == 0
            && self.done_markers == 1
            && self.events_after_done == 0
            && matches!(self.finish_reason.as_deref(), Some("stop" | "length"))
            && self.measured.prompt_tokens.is_some()
            && self.measured.completion_tokens.is_some_and(|count| count > 0)
    }
}

/// What one unstreamed chat completion returned.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompletionSummary {
    /// The HTTP status.
    pub http_status: u16,
    /// The finish reason.
    pub finish_reason: Option<String>,
    /// The code of an error body.
    pub error_code: Option<String>,
    /// Usage and timings.
    pub measured: Measured,
}

/// A client for one server.
#[derive(Debug, Clone)]
pub struct ApiClient {
    client: reqwest::Client,
    base: String,
}

fn failure(action: &'static str, error: &reqwest::Error) -> SupportError {
    let kind = if error.is_timeout() {
        "timed out"
    } else if error.is_connect() {
        "could not connect"
    } else if error.is_decode() {
        "the body was not the expected JSON"
    } else {
        "the request failed"
    };
    SupportError::Http {
        action,
        message: kind.to_owned(),
    }
}

impl ApiClient {
    /// A client for the server at `address`. It uses no proxy.
    ///
    /// # Errors
    ///
    /// [`SupportError::Http`] where the client cannot be built.
    pub fn new(address: SocketAddr) -> Result<Self, SupportError> {
        let client = reqwest::Client::builder()
            .no_proxy()
            .connect_timeout(CONNECT_LIMIT)
            .build()
            .map_err(|error| failure("client setup", &error))?;
        Ok(Self {
            client,
            base: format!("http://{address}"),
        })
    }

    /// The HTTP status of `GET /ready`.
    ///
    /// # Errors
    ///
    /// [`SupportError::Http`] where the server does not answer.
    pub async fn ready_status(&self) -> Result<u16, SupportError> {
        let response = self
            .client
            .get(format!("{}/ready", self.base))
            .timeout(PROBE_LIMIT)
            .send()
            .await
            .map_err(|error| failure("GET /ready", &error))?;
        Ok(response.status().as_u16())
    }

    /// The engine's process id as `GET /status` reports it, if it does.
    ///
    /// # Errors
    ///
    /// [`SupportError::Http`] where the server does not answer with JSON.
    pub async fn engine_pid(&self) -> Result<Option<u32>, SupportError> {
        let document: Value = self
            .client
            .get(format!("{}/status", self.base))
            .timeout(PROBE_LIMIT)
            .send()
            .await
            .map_err(|error| failure("GET /status", &error))?
            .json()
            .await
            .map_err(|error| failure("GET /status", &error))?;
        Ok(document
            .get("engine_pid")
            .and_then(Value::as_u64)
            .and_then(|pid| u32::try_from(pid).ok()))
    }

    fn chat_body(max_tokens: u32, stream: bool) -> Value {
        let mut body = json!({
            "messages": [{"role": "user", "content": PROMPT}],
            "max_tokens": max_tokens,
            "stream": stream,
        });
        if stream && let Some(fields) = body.as_object_mut() {
            fields.insert("stream_options".to_owned(), json!({"include_usage": true}));
        }
        body
    }

    /// Streams one chat completion and counts what it carries. `on_content`
    /// is called once, when the first event with generated text arrives.
    ///
    /// # Errors
    ///
    /// [`SupportError::Http`] where the request cannot be sent. A failure
    /// while reading is reported in the summary.
    pub async fn stream_chat<F>(
        &self,
        max_tokens: u32,
        on_content: F,
    ) -> Result<StreamSummary, SupportError>
    where
        F: FnOnce(),
    {
        let mut response = self
            .client
            .post(format!("{}/v1/chat/completions", self.base))
            .json(&Self::chat_body(max_tokens, true))
            .send()
            .await
            .map_err(|error| failure("POST /v1/chat/completions", &error))?;
        let mut summary = StreamSummary {
            http_status: response.status().as_u16(),
            ..StreamSummary::default()
        };
        let mut on_content = Some(on_content);
        let mut pending: Vec<u8> = Vec::new();
        loop {
            match tokio::time::timeout(CHUNK_LIMIT, response.chunk()).await {
                Err(_) => summary.interruption = Some(Interruption::Stalled),
                Ok(Err(_)) => summary.interruption = Some(Interruption::Transport),
                Ok(Ok(Some(chunk))) => {
                    pending.extend_from_slice(&chunk);
                    let before = summary.content_chunks;
                    drain_events(&mut pending, &mut summary);
                    if summary.content_chunks > before
                        && let Some(notify) = on_content.take()
                    {
                        notify();
                    }
                    continue;
                }
                Ok(Ok(None)) => {}
            }
            break;
        }
        if summary.http_status != 200 && summary.error_code.is_none() {
            summary.error_code = serde_json::from_slice::<Value>(&pending)
                .ok()
                .and_then(|body| error_code_of(&body));
        } else if !pending.is_empty() {
            summary.malformed_events += 1;
        }
        Ok(summary)
    }

    /// Sends one unstreamed chat completion.
    ///
    /// # Errors
    ///
    /// [`SupportError::Http`] where the server does not answer with JSON.
    pub async fn complete_chat(&self, max_tokens: u32) -> Result<CompletionSummary, SupportError> {
        let response = self
            .client
            .post(format!("{}/v1/chat/completions", self.base))
            .timeout(COMPLETION_LIMIT)
            .json(&Self::chat_body(max_tokens, false))
            .send()
            .await
            .map_err(|error| failure("POST /v1/chat/completions", &error))?;
        let http_status = response.status().as_u16();
        let body: Value = response
            .json()
            .await
            .map_err(|error| failure("POST /v1/chat/completions", &error))?;
        let mut measured = Measured::default();
        read_measured(&body, &mut measured);
        Ok(CompletionSummary {
            http_status,
            finish_reason: finish_reason_of(&body),
            error_code: error_code_of(&body),
            measured,
        })
    }
}

/// Takes every whole event off the front of `pending` and counts it.
fn drain_events(pending: &mut Vec<u8>, summary: &mut StreamSummary) {
    while let Some(end) = pending.windows(2).position(|pair| pair == b"\n\n") {
        let block: Vec<u8> = pending.drain(..end + 2).collect();
        let text = String::from_utf8_lossy(&block);
        for line in text.lines() {
            if let Some(data) = line.strip_prefix("data:") {
                count_event(data.trim(), summary);
            }
        }
    }
}

fn count_event(data: &str, summary: &mut StreamSummary) {
    if data == "[DONE]" {
        summary.done_markers += 1;
        return;
    }
    if summary.done_markers > 0 {
        summary.events_after_done += 1;
    }
    let Ok(event) = serde_json::from_str::<Value>(data) else {
        summary.malformed_events += 1;
        return;
    };
    if let Some(code) = error_code_of(&event) {
        summary.error_code = Some(code);
    }
    let has_text = event
        .pointer("/choices/0/delta/content")
        .and_then(Value::as_str)
        .is_some_and(|text| !text.is_empty());
    if has_text {
        summary.content_chunks += 1;
    }
    if let Some(reason) = finish_reason_of(&event) {
        summary.finish_reason = Some(reason);
    }
    read_measured(&event, &mut summary.measured);
}

fn error_code_of(document: &Value) -> Option<String> {
    document.get("error").map(|error| {
        match error.get("code").and_then(Value::as_str) {
            Some("engine_recovering") => "engine_recovering",
            _ => "other_error",
        }.to_owned()
    })
}

fn finish_reason_of(document: &Value) -> Option<String> {
    document
        .pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
        .map(|reason| match reason {
            "stop" | "length" => reason.to_owned(),
            _ => "other_reason".to_owned(),
        })
}

fn read_measured(document: &Value, measured: &mut Measured) {
    let number = |pointer: &str| document.pointer(pointer).and_then(Value::as_u64);
    let slots = [
        ("/usage/prompt_tokens", &mut measured.prompt_tokens),
        ("/usage/completion_tokens", &mut measured.completion_tokens),
        ("/timings/prefill_micros", &mut measured.prefill_micros),
        ("/timings/decode_micros", &mut measured.decode_micros),
        ("/timings/wall_micros", &mut measured.wall_micros),
    ];
    for (pointer, slot) in slots {
        if let Some(value) = number(pointer) {
            *slot = Some(value);
        }
    }
}
