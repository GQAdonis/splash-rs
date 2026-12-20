//! The stream a chat request returns.

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::Stream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::{Instant, Sleep, sleep_until};
use tracing::Instrument;

use crate::error::Error;
use crate::types::Event;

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
    if expiry.deadline() > Instant::now() {
        tokio::select! {
            biased;
            () = expiry => {},
            result = work => return Ok(result),
        }
    }
    Err(Error::EngineRequest {
        code: "deadline_exceeded".to_owned(),
        message: "the deadline passed before the reply ended".to_owned(),
        retryable: false,
        retry_after_seconds: 0,
    })
}

/// The events of one chat request.
///
/// The stream yields [`Event::Content`] items and then exactly one last item:
/// [`Event::Done`], or an [`Error`]. After that it ends.
///
/// Dropping the stream before its last item cancels the request: a managed
/// engine is told to stop it, and an attached host closes its connection, on
/// which the server stops it.
pub struct ChatStream {
    events: mpsc::Receiver<Result<Event, Error>>,
    pump: JoinHandle<()>,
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
            // Drop the HTTP response or engine stream before waiting for a
            // stalled consumer to make room for the terminal error.
            if let Err(error) = before_deadline(sleep_until(deadline), work).await {
                let _ = sender.send(Err(error)).await;
            }
        };
        let pump = tokio::spawn(task.in_current_span());
        Self { events, pump }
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
        self.events.poll_recv(context)
    }
}

impl fmt::Debug for ChatStream {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ChatStream").finish_non_exhaustive()
    }
}
