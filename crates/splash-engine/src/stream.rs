//! A request's event stream and the buffer behind it.
//!
//! The supervisor appends to the buffer and never waits; the consumer drains
//! it. Consecutive token batches are merged, so the buffer holds at most the
//! tokens the request may produce, a start and a terminal.

use std::collections::VecDeque;
use std::fmt;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

use futures::Stream;
use tokio::sync::mpsc;

use crate::error::EngineError;
use crate::request::RequestEvent;

/// What a stream asks the supervisor to do with its request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Control {
    /// End the request as cancelled.
    Cancel(u64),
    /// End the request as a completed stop.
    Stop(u64),
}

#[derive(Default)]
struct Buffer {
    events: VecDeque<RequestEvent>,
    waker: Option<Waker>,
    /// The consumer is gone; nothing more is kept.
    detached: bool,
}

#[derive(Default)]
struct Slot {
    buffer: Mutex<Buffer>,
}

impl Slot {
    /// The buffer holds plain data, so a panic while it was locked leaves
    /// nothing half-done: a poisoned lock is taken as it is.
    fn lock(&self) -> MutexGuard<'_, Buffer> {
        self.buffer.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Creates the two ends of one request's stream.
pub(crate) fn channel(
    request_id: u64,
    controls: mpsc::UnboundedSender<Control>,
    cancel_work: Option<Arc<AtomicBool>>,
) -> (Producer, RequestStream) {
    let slot = Arc::new(Slot::default());
    let producer = Producer {
        slot: Arc::clone(&slot),
        finished: false,
    };
    let stream = RequestStream {
        request_id,
        slot,
        controls,
        cancel_work,
        terminal_seen: false,
        end_requested: false,
    };
    (producer, stream)
}

/// The supervisor's end: appends events and guarantees one terminal.
pub(crate) struct Producer {
    slot: Arc<Slot>,
    finished: bool,
}

impl Producer {
    /// Appends an event that is not terminal.
    pub(crate) fn push(&self, event: RequestEvent) {
        let waker = {
            let mut buffer = self.slot.lock();
            if buffer.detached {
                return;
            }
            let unmerged = match event {
                RequestEvent::Tokens(tokens) => match buffer.events.back_mut() {
                    Some(RequestEvent::Tokens(buffered)) => {
                        buffered.extend(tokens);
                        None
                    }
                    _ => Some(RequestEvent::Tokens(tokens)),
                },
                other => Some(other),
            };
            if let Some(event) = unmerged {
                buffer.events.push_back(event);
            }
            buffer.waker.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Appends the terminal event. Only the first call has an effect.
    pub(crate) fn finish(&mut self, terminal: RequestEvent) {
        if !self.finished {
            self.finished = true;
            self.push(terminal);
        }
    }
}

impl Drop for Producer {
    /// A producer dropped without a terminal means the supervisor is gone.
    fn drop(&mut self) {
        self.finish(RequestEvent::Failed(EngineError::Stopped));
    }
}

/// The events of one request, in order, ending with exactly one terminal
/// event ([`RequestEvent::Done`] or [`RequestEvent::Failed`]).
///
/// Dropping the stream before its terminal event cancels the request.
pub struct RequestStream {
    request_id: u64,
    cancel_work: Option<Arc<AtomicBool>>,
    slot: Arc<Slot>,
    controls: mpsc::UnboundedSender<Control>,
    terminal_seen: bool,
    end_requested: bool,
}

impl RequestStream {
    /// The id the supervisor assigned to the request.
    #[must_use]
    pub fn request_id(&self) -> u64 {
        self.request_id
    }

    /// Asks the engine to cancel the request. The stream then ends with
    /// `Done` whose finish is `Cancelled`, unless the request ended first.
    pub fn cancel(&mut self) {
        self.request_end(Control::Cancel(self.request_id));
    }

    /// Asks the engine to stop the request and keep its output. The stream
    /// then ends with `Done` whose finish is `Stop`, or `Cancelled` when
    /// nothing was generated yet, unless the request ended first.
    pub fn stop(&mut self) {
        self.request_end(Control::Stop(self.request_id));
    }

    fn request_end(&mut self, control: Control) {
        if self.terminal_seen || self.end_requested {
            return;
        }
        self.end_requested = true;
        // A queued reply can reach the writer before the supervisor handles
        // this control. Invalidate it synchronously with the caller's intent.
        if let Some(cancel_work) = &self.cancel_work {
            cancel_work.store(true, Ordering::Release);
        }
        // A closed channel means the supervisor is gone, and the request with it.
        let _ = self.controls.send(control);
    }
}

impl Stream for RequestStream {
    type Item = RequestEvent;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.terminal_seen {
            return Poll::Ready(None);
        }
        let next = {
            let mut buffer = self.slot.lock();
            let next = buffer.events.pop_front();
            if next.is_none() {
                buffer.waker = Some(context.waker().clone());
            }
            next
        };
        match next {
            Some(event) => {
                if event.is_terminal() {
                    self.terminal_seen = true;
                }
                Poll::Ready(Some(event))
            }
            None => Poll::Pending,
        }
    }
}

impl Drop for RequestStream {
    fn drop(&mut self) {
        if self.terminal_seen {
            return;
        }
        {
            let mut buffer = self.slot.lock();
            buffer.detached = true;
            buffer.events.clear();
            buffer.waker = None;
        }
        self.request_end(Control::Cancel(self.request_id));
    }
}

impl fmt::Debug for RequestStream {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RequestStream")
            .field("request_id", &self.request_id)
            .field("terminal_seen", &self.terminal_seen)
            .field("end_requested", &self.end_requested)
            .finish_non_exhaustive()
    }
}
