//! A streamed chat completion as server-sent events.
//!
//! Each event is one line `data: <json>` and a blank line. The first chunk
//! carries the assistant role, later ones content, the last choices chunk a
//! `finish_reason`; with `stream_options.include_usage` a chunk with no
//! choices then carries `usage` and `timings`; `data: [DONE]` ends the
//! stream. A failure after the stream began is one `{"error": ...}` event,
//! after which the stream ends without `[DONE]`.

use std::collections::VecDeque;
use std::convert::Infallible;

use axum::response::sse::{Event as SseEvent, Sse};
use axum::response::{IntoResponse, Response};
use futures::StreamExt;
use serde_json::{Value, json};
use splash_core::{ChatStream, Completion, Error, Event, FinishReason, Usage};
use tracing::Instrument;

use crate::error::ApiError;

/// The payload that ends a stream.
const DONE: &str = "[DONE]";

/// What every chunk of one reply repeats.
pub(crate) struct ReplyIdentity {
    /// `chatcmpl-` and the request's id.
    pub(crate) id: String,
    /// When the reply began, in seconds since the Unix epoch.
    pub(crate) created: u64,
    /// The served model's id.
    pub(crate) model: String,
}

impl ReplyIdentity {
    fn chunk(&self, delta: &Value, finish_reason: Option<&str>) -> String {
        json!({
            "id": self.id,
            "object": "chat.completion.chunk",
            "created": self.created,
            "model": self.model,
            "choices": [{"index": 0, "delta": delta, "finish_reason": finish_reason}],
        })
        .to_string()
    }

    fn usage_chunk(&self, completion: &Completion) -> String {
        json!({
            "id": self.id,
            "object": "chat.completion.chunk",
            "created": self.created,
            "model": self.model,
            "choices": [],
            "usage": usage_json(completion.usage),
            "timings": completion.timings,
        })
        .to_string()
    }
}

/// Token counts as OpenAI writes them.
pub(crate) fn usage_json(usage: Usage) -> Value {
    json!({
        "prompt_tokens": usage.prompt_tokens,
        "completion_tokens": usage.completion_tokens,
        "total_tokens": u64::from(usage.prompt_tokens) + u64::from(usage.completion_tokens),
    })
}

/// One reply being written. It owns the library's stream and nothing else
/// holds it: when the client goes away the response body is dropped, this is
/// dropped with it, and the library cancels the request.
struct Reply {
    /// The library's stream, until its last item has been read.
    events: Option<ChatStream>,
    /// Payloads ready to be written, oldest first.
    queue: VecDeque<String>,
    identity: ReplyIdentity,
    include_usage: bool,
}

impl Reply {
    fn finish(&mut self, completion: &Completion) {
        let reason = completion.finish_reason;
        tracing::info!(
            completion_id = %self.identity.id,
            stream = true,
            finish_reason = reason.as_str(),
            prompt_tokens = completion.usage.prompt_tokens,
            completion_tokens = completion.usage.completion_tokens,
            prefill_micros = completion.timings.prefill_micros,
            decode_micros = completion.timings.decode_micros,
            wall_micros = completion.timings.wall_micros,
            "chat completion finished"
        );
        // A cancelled request sends nothing further.
        if reason == FinishReason::Cancelled {
            return;
        }
        self.queue
            .push_back(self.identity.chunk(&json!({}), Some(reason.as_str())));
        if self.include_usage {
            self.queue.push_back(self.identity.usage_chunk(completion));
        }
        self.queue.push_back(DONE.to_owned());
    }

    fn fail(&mut self, error: Error) {
        tracing::warn!(
            completion_id = %self.identity.id,
            code = error.code(),
            "chat completion stream ended with an error"
        );
        self.queue.push_back(ApiError::from(error).payload().to_string());
    }
}

/// The next event of the reply, or `None` once everything is written.
async fn next_event(mut reply: Reply) -> Option<(Result<SseEvent, Infallible>, Reply)> {
    loop {
        if let Some(payload) = reply.queue.pop_front() {
            return Some((Ok(SseEvent::default().data(payload)), reply));
        }
        let item = reply.events.as_mut()?.next().await;
        match item {
            Some(Ok(Event::Content(text))) => {
                let chunk = reply.identity.chunk(&json!({"content": text}), None);
                reply.queue.push_back(chunk);
            }
            Some(Ok(Event::Done(completion))) => {
                reply.events = None;
                reply.finish(&completion);
            }
            // An event kind a later library version adds carries nothing this
            // phase writes.
            Some(Ok(_)) => {}
            Some(Err(error)) => {
                reply.events = None;
                reply.fail(error);
            }
            None => {
                reply.events = None;
                reply.fail(Error::Stopped);
            }
        }
    }
}

/// The streamed response for `events`.
pub(crate) fn respond(
    events: ChatStream,
    identity: ReplyIdentity,
    include_usage: bool,
) -> Response {
    let first = identity.chunk(&json!({"role": "assistant", "content": ""}), None);
    let reply = Reply {
        events: Some(events),
        queue: VecDeque::from([first]),
        identity,
        include_usage,
    };
    // Axum polls the body after the handler has returned.
    let span = tracing::Span::current();
    Sse::new(futures::stream::unfold(reply, move |reply| {
        next_event(reply).instrument(span.clone())
    }))
    .into_response()
}
