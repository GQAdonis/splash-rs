//! The stream a chat request returns.

use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::Stream;
use tokio::sync::mpsc;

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
}

impl ChatStream {
    /// The two ends of one request's stream.
    #[cfg_attr(
        not(any(feature = "managed", feature = "attach")),
        allow(dead_code)
    )]
    pub(crate) fn channel() -> (EventSender, Self) {
        let (sender, events) = mpsc::channel(EVENT_QUEUE);
        (sender, Self { events })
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
