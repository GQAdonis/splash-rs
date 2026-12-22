//! Two independent limits. Disconnect closes the one-use client connection
//! and asks the real worker to unwind. A stalled executor cannot suppress
//! the outer process watchdog. Keep it armed through release or shutdown.
use std::io::Write;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use nix::sys::resource::{UsageWho, getrusage};
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use serde_json::Value;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

use super::{Fault, MISSING, Result, live, observe};

const GUARD: Fault = Fault::Blocked("pattern watchdog unavailable or intervened");
pub(super) const MEMORY: u64 = 512 << 20;
const TIME: Duration = Duration::from_secs(15);

fn peak() -> Option<u64> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    u64::try_from(getrusage(UsageWho::RUSAGE_SELF).ok()?.max_rss()).ok().filter(|v| *v > 0)
}

#[derive(Default)]
struct Slot {
    start: OnceLock<(Instant, u128)>,
    close: OnceLock<(Instant, u64)>,
}

pub(super) struct Watch {
    channel: UnixStream,
    floor: u64,
    slots: Vec<Slot>,
    failed: AtomicBool,
    expected: Vec<Vec<String>>,
}

fn send(channel: &UnixStream, word: u64) -> Result<()> {
    let mut socket = channel;
    socket.write_all(&word.to_le_bytes()).map_err(|_| GUARD)
}

impl observe::PatternWitness for Watch {
    fn opened(&self, request_id: &str, validation_id: usize) {
        let start = Instant::now();
        let armed = (|| {
            let time = ClockId::CLOCK_MONOTONIC.now().ok()?.num_nanoseconds();
            send(&self.channel, u64::try_from(time).ok()?).ok()?;
            let id = u128::from_str_radix(request_id, 16).ok()?;
            self.slots.get(validation_id.checked_sub(1)?)?.start.set((start, id)).ok()
        })();
        if armed.is_none() {
            self.failed.store(true, Ordering::Release);
        }
    }

    fn matches(&self, request_id: &str, validation_id: usize, ordinal: u64, input: &str) -> bool {
        let expected = (|| {
            let index = validation_id.checked_sub(1)?;
            let (_, id) = self.slots.get(index)?.start.get()?;
            if u128::from_str_radix(request_id, 16).ok()? != *id {
                return None;
            }
            self.expected.get(index)?.get(usize::try_from(ordinal.checked_sub(1)?).ok()?)
        })();
        expected.is_some_and(|s| input == s)
    }

    fn closed(&self, request_id: &str, validation_id: usize) {
        let closed = (|| {
            let slot = self.slots.get(validation_id.checked_sub(1)?)?;
            let (_, id) = slot.start.get()?;
            if u128::from_str_radix(request_id, 16).ok()? != *id {
                return None;
            }
            slot.close.set((Instant::now(), peak()?)).ok()
        })();
        if closed.is_none() {
            self.failed.store(true, Ordering::Release);
        }
    }
}

impl Watch {
    pub(super) async fn launch(floor: u64, expected: Vec<Vec<String>>) -> Result<(Arc<Self>, Child)> {
        let (channel, peer) = UnixStream::pair().map_err(|_| GUARD)?;
        channel.set_nonblocking(true).map_err(|_| GUARD)?;
        send(&channel, u64::from(std::process::id()))?;
        let mut child = Command::new(env!("CARGO_BIN_EXE_p2a-watchdog"))
            .env_clear().stdin(Stdio::from(OwnedFd::from(peer))).stdout(Stdio::piped())
            .stderr(Stdio::null()).kill_on_drop(true).spawn().map_err(|_| GUARD)?;
        // A failed handshake discards the entire connection. Never continue
        // reading from a pipe after cancelling a partial read.
        let ready = timeout(Duration::from_secs(5), async {
            let mut byte = [0];
            child.stdout.take().ok_or(GUARD)?.read_exact(&mut byte).await.map_err(|_| GUARD)?;
            Ok::<_, Fault>(byte == *b"R")
        }).await;
        if !matches!(ready, Ok(Ok(true))) {
            return Self::terminate(child).await.and(Err(GUARD));
        }
        let slots = (0..expected.len()).map(|_| Slot::default()).collect();
        Ok((Arc::new(Self { channel, floor, slots, expected, failed: AtomicBool::new(false) }), child))
    }

    async fn terminate(mut child: Child) -> Result<()> {
        let _ = child.start_kill();
        child.wait().await.map_err(|_| Fault::Fail("pattern watchdog unreaped"))?;
        Ok(())
    }

    pub(super) async fn finish(&self, mut child: Child) -> Result<()> {
        if send(&self.channel, u64::MAX).is_ok()
            && let Ok(Ok(status)) = timeout(Duration::from_secs(5), child.wait()).await
        {
            return if status.success() { Ok(()) } else { Err(GUARD) };
        }
        Self::terminate(child).await?;
        Err(GUARD)
    }

    fn within_cap(&self) -> Result<u64> {
        let high = peak().ok_or(GUARD)?;
        let upper = high.checked_sub(self.floor).ok_or(GUARD)?;
        if upper >= MEMORY || self.failed.load(Ordering::Acquire) {
            return Err(GUARD);
        }
        Ok(high)
    }

    pub(super) fn started(&self, index: usize) -> Option<u128> {
        self.slots.get(index)?.start.get().map(|(_, id)| *id)
    }

    pub(super) async fn chat(
        &self, service: &live::Live<'_>, body: &Value, index: usize, child: &mut Child,
    ) -> Result<live::Wire> {
        self.within_cap()?;
        let slot = self.slots.get(index).ok_or(MISSING)?;
        if child.try_wait().map_err(|_| GUARD)?.is_some() {
            return Err(GUARD);
        }
        let monitor = async {
            loop {
                if self.failed.load(Ordering::Acquire) {
                    return;
                }
                if let Some((at, _)) = slot.start.get()
                    && slot.close.get().is_none()
                    && (at.elapsed() >= TIME || self.within_cap().is_err())
                {
                    return;
                }
                sleep(Duration::from_millis(1)).await;
            }
        };
        // Child::wait is cancellation safe. Dropping this single-use HTTP
        // future on intervention deliberately disconnects, with no retry.
        tokio::select! {
            result = service.chat(body) => result,
            _ = child.wait() => Err(GUARD),
            _ = monitor => Err(GUARD),
        }
    }

    pub(super) fn release(&self, index: usize, request: &str) -> Result<u64> {
        let slot = self.slots.get(index).ok_or(MISSING)?;
        let &(opened, id) = slot.start.get().ok_or(GUARD)?;
        let &(closed, high) = slot.close.get().ok_or(GUARD)?;
        send(&self.channel, 0)?;
        if self.failed.load(Ordering::Acquire)
            || closed.saturating_duration_since(opened) > TIME
            || high.checked_sub(self.floor).is_none_or(|delta| delta >= MEMORY)
            || u128::from_str_radix(request, 16).ok() != Some(id)
        {
            return Err(GUARD);
        }
        Ok(high)
    }
}
