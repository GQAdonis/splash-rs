//! One request over a single, close-delimited connection. Hyper owns the
//! writer, so its socket lifetime also bounds the generation lease.

use std::fmt;
use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Weak};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::extract::connect_info::Connected;
use axum::serve::IncomingStream;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::mpsc;
use tokio::time::{Instant, Sleep, sleep_until};

use super::head::Head;
use super::{Finished, GatewayListener, IDLE, Identity, UPLOAD_RATE, receive};

struct Lease {
    _guard: Box<dyn Send>,
    deadline: Instant,
}

enum Update {
    Acquired(Lease),
    Tighten(Instant),
}

/// Only a weak read handle and a one-way transfer to the transport. Cloning
/// this into a response stream cannot keep the socket or a permit alive.
#[derive(Clone)]
pub(crate) struct Peer {
    id: Identity,
    read: Weak<OwnedReadHalf>,
    handoff: mpsc::Sender<Update>,
}

impl fmt::Debug for Peer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Peer").field("seq", &self.id.seq).finish()
    }
}

impl Peer {
    pub(super) fn local(addr: SocketAddr) -> Self {
        let (handoff, _) = mpsc::channel(1);
        Self {
            id: Identity { seq: 0, port: addr.port() },
            read: Weak::new(),
            handoff,
        }
    }

    pub(crate) fn seq(&self) -> u64 {
        self.id.seq
    }

    /// One handoff per admitted generation. If the transport has already
    /// gone away, the unsent lease drops here.
    pub(crate) fn hold(&self, guard: impl Send + 'static, deadline: Instant) {
        let lease = Lease { _guard: Box::new(guard), deadline };
        let _ = self.handoff.try_send(Update::Acquired(lease));
    }

    /// A parsed request may shorten, but never extend, its outer deadline.
    pub(crate) fn tighten(&self, deadline: Instant) {
        let _ = self.handoff.try_send(Update::Tighten(deadline));
    }

    /// Only used after the complete body has arrived. No subsequent bytes
    /// on a one-request connection belong to another admitted operation.
    pub(crate) async fn disconnected(&self) {
        let Some(read) = self.read.upgrade() else {
            return;
        };
        loop {
            // Both waits are cancellation safe. Bytes are consumed only
            // after selecting readable, and never re-used by the HTTP stack.
            tokio::select! {
                _ = self.handoff.closed() => return,
                result = read.readable() => {
                    if result.is_err() {
                        return;
                    }
                }
            }
            match read.try_read(&mut [0; 1024]) {
                Ok(0) => return,
                Err(e) if e.kind() != io::ErrorKind::WouldBlock => return,
                _ => {}
            }
        }
    }
}

impl Connected<IncomingStream<'_, GatewayListener>> for Peer {
    fn connect_info(stream: IncomingStream<'_, GatewayListener>) -> Self {
        stream.remote_addr().clone()
    }
}

pub(crate) struct Transport {
    id: Identity,
    reader: Arc<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    replay: io::Cursor<Vec<u8>>,
    remaining: usize,
    upload_deadline: Instant,
    finished: mpsc::Sender<Finished>,
    handoff: mpsc::Receiver<Update>,
    lease: Option<Lease>,
    last_read: Instant,
    stalled: Option<Pin<Box<Sleep>>>,
}

impl Transport {
    pub(super) fn new(
        id: Identity,
        socket: TcpStream,
        head: Head,
        max_body: usize,
        finished: mpsc::Sender<Finished>,
    ) -> (Self, Peer) {
        let (read, writer) = socket.into_split();
        let reader = Arc::new(read);
        // Exactly one acquisition and at most one tighter deadline. The
        // socket owns the permit even before its first response write.
        let (handoff, rx) = mpsc::channel(2);
        let peer = Peer { id, read: Arc::downgrade(&reader), handoff };
        let now = Instant::now();
        let transfer = Duration::from_secs(head.declared.min(max_body) as u64) / UPLOAD_RATE;
        let upload_deadline = (now + IDLE).checked_add(transfer).unwrap_or(now + IDLE);
        let transport = Self {
            id,
            reader,
            writer,
            replay: io::Cursor::new(head.bytes),
            remaining: head.unread,
            upload_deadline,
            finished,
            handoff: rx,
            lease: None,
            last_read: now,
            stalled: None,
        };
        (transport, peer)
    }

    fn receive_updates(&mut self) {
        while let Ok(update) = self.handoff.try_recv() {
            match update {
                Update::Acquired(lease) => self.lease = Some(lease),
                Update::Tighten(deadline) => {
                    if let Some(lease) = &mut self.lease {
                        lease.deadline = lease.deadline.min(deadline);
                    }
                }
            }
        }
    }

    fn poll_stall(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<usize>> {
        if self.remaining == 0 {
            // When Hyper stops polling the body because writes are backed
            // up, a reset or FIN must still cancel the outstanding job.
            match receive(self.reader.as_ref().as_ref(), cx, &mut [0; 1024]) {
                Poll::Ready(Ok(0) | Err(_)) => {
                    return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
                }
                Poll::Ready(Ok(_)) => cx.waker().wake_by_ref(),
                Poll::Pending => {}
            }
        }
        let idle = Instant::now() + IDLE;
        let deadline = self.lease.as_ref().map_or(idle, |lease| idle.min(lease.deadline));
        let timer = self.stalled.get_or_insert_with(|| Box::pin(sleep_until(deadline)));
        ready!(timer.as_mut().poll(cx));
        Poll::Ready(Err(io::ErrorKind::TimedOut.into()))
    }
}

impl AsyncRead for Transport {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if this.replay.position() < this.replay.get_ref().len() as u64 || buf.remaining() == 0 {
            let result = Pin::new(&mut this.replay).poll_read(cx, buf);
            if this.replay.position() == this.replay.get_ref().len() as u64 {
                this.replay = io::Cursor::new(Vec::new());
            }
            return result;
        }
        let socket = this.reader.as_ref().as_ref();
        if this.remaining == 0 {
            // No pipelining. Let Hyper observe a disconnect without
            // handing any subsequent request to the router.
            return match receive(socket, cx, &mut [0; 1024]) {
                Poll::Ready(Ok(0)) => Poll::Ready(Ok(())),
                Poll::Ready(Err(e)) => Poll::Ready(Err(e)),
                Poll::Ready(Ok(_)) => {
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
                Poll::Pending => Poll::Pending,
            };
        }
        let n = buf.remaining().min(this.remaining);
        let count = ready!(receive(socket, cx, buf.initialize_unfilled_to(n)))?;
        buf.advance(count);
        this.remaining -= count;
        this.last_read = Instant::now();
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for Transport {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let this = self.get_mut();
        this.receive_updates();
        if this.stalled.as_ref().is_some_and(|timer| timer.deadline() <= Instant::now()) {
            return Poll::Ready(Err(io::ErrorKind::TimedOut.into()));
        }
        // Let a writable peer receive a terminal timeout response. Only
        // waits for write progress are clipped at the request deadline.
        match Pin::new(&mut this.writer).poll_write(cx, bytes) {
            Poll::Pending => this.poll_stall(cx),
            result => {
                this.stalled = None;
                result
            }
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().writer).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().writer).poll_shutdown(cx)
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        // Exactly one completion per transport. On shutdown the listener
        // has gone away and both halves simply close here. Neither the
        // response lease nor the read loop moves into the linger queue.
        self.receive_updates();
        let mut deadline = self.upload_deadline;
        if let Some(lease) = self.lease.take() {
            deadline = deadline.min(lease.deadline);
        }
        let _ = self.finished.try_send(Finished {
            id: self.id,
            reader: Arc::clone(&self.reader),
            remaining: self.remaining,
            deadline,
            idle: self.last_read + IDLE,
        });
    }
}
