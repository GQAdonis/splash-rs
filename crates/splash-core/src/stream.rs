//! The stream a chat request returns.

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::{Stream, StreamExt};
use splash_chat::{OutputCollector, OutputDelta, OutputFinish};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, Sleep, sleep_until};
use tracing::Instrument;

use crate::error::Error;
use crate::types::{ChatOutput, Event, FinishReason};

/// Events that may wait for a consumer before generation waits for it.
const EVENT_QUEUE: usize = 64;

/// The sending end the generation task holds.
#[cfg_attr(
    not(any(feature = "managed", feature = "attach")),
    allow(dead_code)
)]
pub(crate) type EventSender = mpsc::Sender<Result<Event, Error>>;

/// Setup and the stream pump share one expiration. Expiry abandons the
/// request entirely, including any pending send, so no partial read or
/// unsent event is retried. An accepted engine submission cancels on drop.
pub(crate) async fn before_deadline<T>(
    expiry: Sleep,
    work: impl Future<Output = T>,
) -> Result<T, Error> {
    let deadline = expiry.deadline();
    if deadline > Instant::now() {
        tokio::select! {
            biased;
            () = expiry => {},
            result = work => {
                if Instant::now() < deadline {
                    return Ok(result);
                }
            },
        }
    }
    Err(deadline_error())
}

pub(crate) fn deadline_error() -> Error {
    Error::EngineRequest {
        code: "deadline_exceeded".to_owned(),
        message: "the deadline passed before the reply ended".to_owned(),
        retryable: false,
        retry_after_seconds: 0,
    }
}

/// The events of one chat request.
///
/// The stream yields text, reasoning and indexed call deltas followed by
/// exactly one last item:
/// [`Event::Done`], or an [`Error`]. After that it ends.
///
/// Dropping the stream before its last item cancels the request: a managed
/// engine is told to stop it, and an attached host closes its connection, on
/// which the server stops it.
pub struct ChatStream {
    events: Option<mpsc::Receiver<Result<Event, Error>>>,
    pump: JoinHandle<()>,
    deadline: Instant,
}

impl ChatStream {
    /// Carry the caller's span into a task owned by this stream.
    #[cfg_attr(
        not(any(feature = "managed", feature = "attach")),
        allow(dead_code)
    )]
    pub(crate) fn spawn<F>(deadline: Instant, start: impl FnOnce(EventSender) -> F) -> Self
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let (sender, events) = mpsc::channel(EVENT_QUEUE);
        let work = start(sender.clone());
        let task = async move {
            // Abandon pending sends on expiry. A full queue already has data
            // to wake its reader, which discards that data at the deadline.
            if let Err(error) = before_deadline(sleep_until(deadline), work).await {
                let _ = sender.try_send(Err(error));
            }
        };
        let pump = tokio::spawn(task.in_current_span());
        Self { events: Some(events), pump, deadline }
    }

    /// Assemble this stream from its first event, preserving call indices.
    /// Incomplete invocations are discarded on a stop or length cutoff.
    ///
    /// # Errors
    ///
    /// Propagates generation errors and rejects incomplete or malformed
    /// successful tool calls with [`Error::InvalidOutput`].
    pub(crate) async fn into_output(mut self) -> Result<ChatOutput, Error> {
        let mut content = String::new();
        let mut reasoning_content = String::new();
        let mut calls = OutputCollector::default();
        while let Some(event) = self.next().await {
            let delta = match event? {
                Event::Content(text) => {
                    content.push_str(&text);
                    continue;
                }
                Event::Reasoning(text) => {
                    reasoning_content.push_str(&text);
                    continue;
                }
                Event::ToolStart { index, id, name } => OutputDelta::ToolStart { index, id, name },
                Event::ToolArguments { index, fragment } => {
                    OutputDelta::ToolArguments { index, fragment }
                }
                Event::Done(completion) => {
                    let tool_calls = if completion.finish_reason == FinishReason::ToolCalls {
                        // JSON parsing may outlive cancellation. The worker
                        // owns only these fragments and cannot publish a result.
                        let task = tokio::task::spawn_blocking(move || {
                            calls.finish(OutputFinish::ToolCalls)
                        });
                        before_deadline(sleep_until(self.deadline), task)
                            .await?
                            .map_err(|_| Error::Stopped)?
                            .map_err(|_| Error::InvalidOutput)?
                            .tool_calls
                    } else {
                        Vec::new()
                    };
                    return Ok(ChatOutput { content, reasoning_content, tool_calls, completion });
                }
            };
            calls.push(&delta).map_err(|_| Error::InvalidOutput)?;
        }
        Err(Error::Stopped)
    }
}

impl Drop for ChatStream {
    fn drop(&mut self) {
        // Dropping the pump drops the engine request or attached HTTP response,
        // including when a slow consumer has filled the event queue.
        self.pump.abort();
    }
}

impl Stream for ChatStream {
    type Item = Result<Event, Error>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let Some(events) = self.events.as_mut() else {
            return Poll::Ready(None);
        };
        let result = events.poll_recv(context);
        // A stalled reader may still have a whole queued reply. Enforce
        // the invocation deadline even when the pump has already finished.
        if Instant::now() >= self.deadline {
            self.events = None;
            self.pump.abort();
            return Poll::Ready(Some(Err(deadline_error())));
        }
        match result {
            Poll::Ready(Some(Err(_) | Ok(Event::Done(_)))) => self.events = None,
            Poll::Ready(None) => {
                self.events = None;
                return Poll::Ready(Some(Err(Error::Stopped)));
            }
            _ => {}
        }
        result
    }
}

impl fmt::Debug for ChatStream {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ChatStream").finish_non_exhaustive()
    }
}
