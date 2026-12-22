//! OpenAI Chat Completions SSE. Only a successful terminal event may
//! publish finish timings and usage. Both success and error end in [DONE].

use std::collections::VecDeque;
use std::convert::Infallible;
use std::time::Duration;

use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use futures::StreamExt;
use serde::Serialize;
use splash_core::{ChatStream, Completion, Error, Event};
use tracing::Instrument;

use crate::error::ApiError;
use crate::response::{Accounting, Counts, Metrics, Timings, log_completion};

const DONE: &str = "[DONE]";
const KEEPALIVE: Duration = Duration::from_secs(2);

/// Stable for every chunk of this reply, including idle and usage events.
#[derive(Clone, Serialize)]
pub(crate) struct ReplyIdentity {
    pub(crate) id: String,
    pub(crate) created: u64,
    pub(crate) model: String,
}

#[derive(Serialize)]
struct Chunk<'a> {
    #[serde(flatten)]
    identity: &'a ReplyIdentity,
    object: &'static str,
    choices: &'a [Choice<'a>],
    #[serde(skip_serializing_if = "Option::is_none")]
    timings: Option<&'a Timings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage: Option<&'a Counts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metrics: Option<&'a Metrics>,
}

#[derive(Serialize)]
struct Choice<'a> {
    index: usize,
    delta: Delta<'a>,
    finish_reason: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Delta<'a> {
    Start { role: &'static str, content: &'static str },
    Content { content: &'a str },
    Reasoning { reasoning_content: &'a str },
    Tool { tool_calls: [ToolDelta<'a>; 1] },
    Empty {},
}

#[derive(Serialize)]
#[serde(untagged)]
enum ToolDelta<'a> {
    Header {
        index: usize,
        id: &'a str,
        #[serde(rename = "type")]
        kind: &'static str,
        function: Name<'a>,
    },
    Continuation {
        index: usize,
        function: Arguments<'a>,
    },
}

#[derive(Serialize)]
struct Name<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct Arguments<'a> {
    arguments: &'a str,
}

impl ReplyIdentity {
    fn choice(
        &self,
        delta: Delta<'_>,
        finish: Option<(&'static str, &Timings)>,
    ) -> Result<SseEvent, ApiError> {
        let choices = [Choice { index: 0, delta, finish_reason: finish.map(|(reason, _)| reason) }];
        SseEvent::default().json_data(Chunk {
            identity: self,
            object: "chat.completion.chunk",
            choices: &choices,
            timings: finish.map(|(_, timings)| timings),
            usage: None,
            metrics: None,
        }).map_err(|_| ApiError::internal())
    }

    fn usage(&self, accounting: &Accounting) -> Result<SseEvent, ApiError> {
        SseEvent::default().json_data(Chunk {
            identity: self,
            object: "chat.completion.chunk",
            choices: &[],
            timings: None,
            usage: Some(&accounting.usage),
            metrics: Some(&accounting.metrics),
        }).map_err(|_| ApiError::internal())
    }
}

/// The body owns the only stream handle. Dropping it cancels the request.
/// Buffer just the initial event or terminal sequence, never a token backlog.
struct Reply {
    events: Option<ChatStream>,
    queue: VecDeque<SseEvent>,
    identity: ReplyIdentity,
    include_usage: bool,
}

impl Reply {
    fn accept(&mut self, event: Event) -> Result<(), ApiError> {
        let delta = match &event {
            Event::Content(content) => Delta::Content { content },
            Event::Reasoning(reasoning_content) => Delta::Reasoning { reasoning_content },
            Event::ToolStart { index, id, name } => Delta::Tool {
                tool_calls: [ToolDelta::Header {
                    index: *index,
                    id,
                    kind: "function",
                    function: Name { name },
                }],
            },
            Event::ToolArguments { index, fragment } => Delta::Tool {
                tool_calls: [ToolDelta::Continuation {
                    index: *index,
                    function: Arguments { arguments: fragment },
                }],
            },
            Event::Done(completion) => return self.finish(completion),
            _ => return Err(ApiError::internal()),
        };
        self.queue.push_back(self.identity.choice(delta, None)?);
        Ok(())
    }

    fn finish(&mut self, completion: &Completion) -> Result<(), ApiError> {
        // Construct both chunks before committing either to the queue.
        let accounting = Accounting::new(completion)?;
        let finish = self.identity.choice(
            Delta::Empty {},
            Some((completion.finish_reason.as_str(), &accounting.timings)),
        )?;
        let usage = self.include_usage.then(|| self.identity.usage(&accounting)).transpose()?;
        self.events = None;
        self.queue.push_back(finish);
        self.queue.extend(usage);
        self.queue.push_back(SseEvent::default().data(DONE));
        log_completion(&self.identity, completion, true);
        Ok(())
    }

    fn fail(&mut self, error: ApiError) {
        self.events = None;
        // Use the same typed envelope as an HTTP refusal. No details from
        // the stream or engine are written to diagnostic output.
        self.queue.push_back(SseEvent::default().data(error.payload().to_string()));
        self.queue.push_back(SseEvent::default().data(DONE));
    }
}

async fn next_event(mut reply: Reply) -> Option<(Result<SseEvent, Infallible>, Reply)> {
    if reply.queue.is_empty() {
        let item = reply.events.as_mut()?.next().await;
        let result = match item {
            Some(Ok(event)) => reply.accept(event),
            Some(Err(error)) => {
                tracing::warn!(
                    completion_id = %reply.identity.id,
                    code = error.code(),
                    "chat completion stream ended with an error"
                );
                Err(ApiError::from(error))
            }
            None => Err(ApiError::from(Error::Stopped)),
        };
        if let Err(error) = result {
            reply.fail(error);
        }
    }
    let event = reply.queue.pop_front()?;
    Some((Ok(event), reply))
}

pub(crate) fn respond(
    events: ChatStream,
    identity: ReplyIdentity,
    include_usage: bool,
) -> Response {
    let first = identity.choice(Delta::Start { role: "assistant", content: "" }, None);
    let idle = identity.choice(Delta::Empty {}, None);
    let (Ok(first), Ok(idle)) = (first, idle) else {
        return ApiError::internal().into_response();
    };
    let reply = Reply {
        events: Some(events),
        queue: VecDeque::from([first]),
        identity,
        include_usage,
    };
    // A buffered call or validated JSON answer can leave a client waiting
    // for data. Splash sends an empty delta, which counts as SSE activity.
    let keepalive = KeepAlive::new().interval(KEEPALIVE).event(idle);
    let span = tracing::Span::current();
    Sse::new(futures::stream::unfold(reply, move |reply| {
        next_event(reply).instrument(span.clone())
    }))
    .keep_alive(keepalive)
    .into_response()
}
