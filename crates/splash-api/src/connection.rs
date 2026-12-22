//! Single-owner HTTP/1 connection ledger. Only complete, well-framed
//! request heads reach Axum. A slow partial head never owns a server task.

mod head;
mod transport;

use std::collections::VecDeque;
use std::future::{Future, poll_fn};
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::serve::Listener;
use tokio::io::AsyncWrite;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio::time::{Instant, Sleep, sleep, sleep_until};

use crate::{ApiConfig, GatewayObserver};
use head::{Arrival, Refusal};
pub(crate) use transport::Peer;
use transport::Transport;

const CAPACITY: usize = ApiConfig::CONNECTION_SLOTS;
const LINGER_CAPACITY: usize = 1024;
const LINGER: Duration = Duration::from_secs(2);
const IDLE: Duration = ApiConfig::IO_IDLE;
const UPLOAD_RATE: u32 = ApiConfig::UPLOAD_BYTES_PER_SECOND;

/// The disposition of one connection at an admission or release boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    /// A holder awaiting its first request head.
    Waiting,
    /// A complete head is being handed to Axum.
    Serving,
    /// Already answered, with a declared upload still outstanding.
    Draining,
    /// An eligible older holder yielded its slot.
    Displaced,
    /// No eligible holder could yield its slot.
    Refused,
    /// The holder timed out while waiting for its peer.
    Expired,
    /// The connection no longer owns a slot.
    Released,
    /// Malformed request line or physical header line.
    Malformed,
    /// Absent, zero, invalid or duplicated length on the wire.
    InvalidLength,
    /// Unsupported transfer framing.
    TransferEncoding,
    /// Multiple or unsupported content encodings.
    ContentEncoding,
    /// Missing, repeated or unsupported JSON type.
    ContentType,
    /// Exceeded the HTTP/1 head buffer.
    OversizedHead,
}

/// After-transition observations. Sequence and loopback source port let
/// the caller match this ledger to independent socket observations.
#[derive(Clone, Copy, Debug)]
pub struct ConnectionEvent {
    /// Monotonic accept sequence for this listener.
    pub seq: u64,
    /// Client's ephemeral port.
    pub port: u16,
    /// Transition that caused the observation.
    pub state: ConnectionState,
    /// Total holders, excluding half-closed sockets lingering for EOF.
    pub holders: usize,
    /// Partial heads.
    pub waiting: usize,
    /// Handed to the HTTP stack.
    pub serving: usize,
    /// Refused uploads being discarded.
    pub draining: usize,
    /// Monotonic observation time.
    pub at: std::time::Instant,
}

#[derive(Clone, Copy)]
struct Identity {
    seq: u64,
    port: u16,
}

struct Waiting {
    socket: TcpStream,
    bytes: Vec<u8>,
    line_complete: bool,
}

struct Finished {
    id: Identity,
    reader: Arc<OwnedReadHalf>,
    remaining: usize,
    deadline: Instant,
    idle: Instant,
}

enum Phase {
    Head(Waiting),
    Drain(Finished),
}

struct Holder {
    id: Identity,
    phase: Phase,
    expiry: Pin<Box<Sleep>>,
}

impl Holder {
    fn eligible(&self) -> bool {
        match &self.phase {
            Phase::Head(head) => head.bytes.len() < head::HEAD_WAIT,
            Phase::Drain(_) => true,
        }
    }

    fn progress(&mut self, cx: &mut Context<'_>) -> Poll<Arrival> {
        match &mut self.phase {
            Phase::Head(head) => {
                head::poll(&head.socket, &mut head.bytes, &mut head.line_complete, cx)
            }
            Phase::Drain(upload) => {
                let mut scratch = [0; 8192];
                let socket = upload.reader.as_ref().as_ref();
                match ready!(receive(socket, cx, &mut scratch)) {
                    Ok(0) | Err(_) => Poll::Ready(Arrival::Closed),
                    Ok(n) => {
                        upload.remaining = upload.remaining.saturating_sub(n);
                        if upload.remaining == 0 {
                            return Poll::Ready(Arrival::Closed);
                        }
                        self.expiry.as_mut().reset(upload.deadline.min(Instant::now() + IDLE));
                        cx.waker().wake_by_ref();
                        Poll::Pending
                    }
                }
            }
        }
    }
}

/// Answered sockets linger outside the slot count. Drop the write half
/// before draining so unread request bytes don't reset the 503 response.
struct Answered {
    reader: Arc<OwnedReadHalf>,
    reply: Option<(OwnedWriteHalf, Vec<u8>, usize)>,
    expiry: Pin<Box<Sleep>>,
}

impl Answered {
    fn poll(&mut self, cx: &mut Context<'_>) -> bool {
        if self.expiry.as_mut().poll(cx).is_ready() {
            return false;
        }
        if let Some((writer, bytes, offset)) = &mut self.reply {
            let Some(pending) = bytes.get(*offset..) else {
                return false;
            };
            match Pin::new(writer).poll_write(cx, pending) {
                Poll::Pending => return true,
                Poll::Ready(Ok(0) | Err(_)) => return false,
                Poll::Ready(Ok(n)) => {
                    *offset += n;
                    if *offset < bytes.len() {
                        cx.waker().wake_by_ref();
                        return true;
                    }
                }
            }
            self.reply = None;
        }
        let mut scratch = [0; 8192];
        match receive(self.reader.as_ref().as_ref(), cx, &mut scratch) {
            Poll::Ready(Ok(0) | Err(_)) => false,
            Poll::Ready(Ok(_)) => {
                cx.waker().wake_by_ref();
                true
            }
            Poll::Pending => true,
        }
    }
}

fn receive(socket: &TcpStream, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<usize>> {
    // Check buffered bytes before the readiness poll so a fully arrived
    // head retains its slot even when scheduling has lagged behind input.
    loop {
        match socket.try_read(buf) {
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                ready!(socket.poll_read_ready(cx))?;
            }
            result => return Poll::Ready(result),
        }
    }
}

pub(crate) struct GatewayListener {
    listener: TcpListener,
    observer: Option<Arc<dyn GatewayObserver>>,
    max_body: usize,
    next_seq: u64,
    holders: VecDeque<Holder>,
    serving: usize,
    answers: VecDeque<Answered>,
    finished: mpsc::Sender<Finished>,
    releases: mpsc::Receiver<Finished>,
    retry: Option<Pin<Box<Sleep>>>,
}

impl GatewayListener {
    pub(crate) fn new(
        listener: TcpListener,
        observer: Option<Arc<dyn GatewayObserver>>,
        max_body: usize,
    ) -> Self {
        // At most one completion per serving slot. A slot is never reused
        // before its completion has been received by this listener.
        let (finished, releases) = mpsc::channel(CAPACITY);
        Self {
            listener,
            observer,
            max_body,
            next_seq: 1,
            holders: VecDeque::new(),
            serving: 0,
            answers: VecDeque::new(),
            finished,
            releases,
            retry: None,
        }
    }

    fn observe(&self, id: Identity, state: ConnectionState) {
        let Some(observer) = &self.observer else {
            return;
        };
        let waiting = self.holders.iter()
            .filter(|holder| matches!(holder.phase, Phase::Head(_)))
            .count();
        observer.connection(ConnectionEvent {
            seq: id.seq,
            port: id.port,
            state,
            holders: self.holders.len() + self.serving,
            waiting,
            serving: self.serving,
            draining: self.holders.len() - waiting,
            at: std::time::Instant::now(),
        });
    }

    fn linger(&mut self, reader: Arc<OwnedReadHalf>, reply: Option<(OwnedWriteHalf, Vec<u8>, usize)>) {
        if self.answers.len() == LINGER_CAPACITY {
            self.answers.pop_front();
        }
        self.answers.push_back(Answered { reader, reply, expiry: Box::pin(sleep(LINGER)) });
    }

    fn refuse(&mut self, socket: TcpStream, refusal: Refusal) {
        let (read, write) = socket.into_split();
        self.linger(Arc::new(read), Some((write, refusal.response(), 0)));
    }

    fn complete(&mut self, done: Finished) {
        let id = done.id;
        self.serving = self.serving.saturating_sub(1);
        let now = Instant::now();
        let deadline = done.deadline.min(done.idle);
        if done.remaining > 0 && now < deadline {
            self.holders.push_back(Holder {
                id,
                phase: Phase::Drain(done),
                expiry: Box::pin(sleep_until(deadline)),
            });
            self.observe(id, ConnectionState::Draining);
        } else {
            self.linger(done.reader, None);
            self.observe(id, ConnectionState::Released);
        }
    }

    fn admit(&mut self, socket: TcpStream, addr: SocketAddr) {
        let id = Identity { seq: self.next_seq, port: addr.port() };
        self.next_seq = self.next_seq.saturating_add(1);
        if self.holders.len() + self.serving >= CAPACITY {
            let candidate = self.holders.iter().position(Holder::eligible);
            let Some(older) = candidate.and_then(|index| self.holders.remove(index)) else {
                self.refuse(socket, Refusal::Capacity);
                self.observe(id, ConnectionState::Refused);
                return;
            };
            if let Phase::Head(waiting) = older.phase {
                self.refuse(waiting.socket, Refusal::Capacity);
            }
            self.observe(older.id, ConnectionState::Displaced);
        }
        self.holders.push_back(Holder {
            id,
            phase: Phase::Head(Waiting { socket, bytes: Vec::new(), line_complete: false }),
            expiry: Box::pin(sleep(IDLE)),
        });
        self.observe(id, ConnectionState::Waiting);
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<(Transport, Peer)> {
        while let Poll::Ready(Some(done)) = self.releases.poll_recv(cx) {
            self.complete(done);
        }
        self.answers.retain_mut(|answer| answer.poll(cx));
        // Only displace a peer after consulting every pending head. Ready
        // requests transfer directly into Axum without an eviction window.
        let mut index = 0;
        while let Some(holder) = self.holders.get_mut(index) {
            let expired = holder.expiry.as_mut().poll(cx).is_ready();
            let arrival = if expired {
                Arrival::Closed
            } else if let Poll::Ready(arrival) = holder.progress(cx) {
                arrival
            } else {
                index += 1;
                continue;
            };
            let Some(holder) = self.holders.remove(index) else {
                break;
            };
            let id = holder.id;
            match (holder.phase, arrival) {
                (Phase::Head(waiting), Arrival::Ready(head)) => {
                    self.serving += 1;
                    self.observe(id, ConnectionState::Serving);
                    return Poll::Ready(Transport::new(
                        id, waiting.socket, head, self.max_body, self.finished.clone(),
                    ));
                }
                (Phase::Head(waiting), Arrival::Refuse(reason)) => {
                    self.refuse(waiting.socket, reason);
                    self.observe(id, reason.state());
                    cx.waker().wake_by_ref();
                }
                (phase, _) => {
                    if let Phase::Drain(done) = phase {
                        self.linger(done.reader, None);
                        cx.waker().wake_by_ref();
                    }
                    let state = if expired { ConnectionState::Expired } else { ConnectionState::Released };
                    self.observe(id, state);
                }
            }
        }
        if let Some(retry) = &mut self.retry {
            ready!(retry.as_mut().poll(cx));
            self.retry = None;
        }
        match ready!(self.listener.poll_accept(cx)) {
            Ok((socket, addr)) => self.admit(socket, addr),
            Err(error) if matches!(
                error.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::ConnectionReset
            ) => {}
            Err(_) => self.retry = Some(Box::pin(sleep(Duration::from_secs(1)))),
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

impl Listener for GatewayListener {
    type Io = Transport;
    type Addr = Peer;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        // The graceful-shutdown select may cancel this future. All progress
        // and all owned sockets remain in the listener between polls.
        poll_fn(|cx| self.poll(cx)).await
    }

    fn local_addr(&self) -> io::Result<Self::Addr> {
        self.listener.local_addr().map(Peer::local)
    }
}
