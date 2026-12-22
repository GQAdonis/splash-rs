//! One independent process per SCHEMA-1 service. Timing starts at the
//! validation hook, never at HTTP ingress, prompt preparation or generation.
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixDatagram;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use splash_api::AdmissionState;
use splash_core::{Observation, WorkerStage};
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

use super::super::{live, observe};
use super::{Context, Fault, Result, workers};

const GUARD: Fault = Fault::Blocked("validation watchdog unavailable or intervened");
const WORKER: u8 = 1;
const CORE: u8 = 2;
const INPUT: u8 = 4;
const SLOT: u8 = 8;
const ALL: u8 = WORKER | CORE | INPUT | SLOT;

#[derive(Default)]
struct Slot {
    start: OnceLock<(Instant, u128)>,
    released: AtomicU8,
}

pub(super) struct Watch {
    channel: UnixDatagram,
    slots: Vec<Slot>,
    lost: AtomicBool,
}

fn send(channel: &UnixDatagram, id: u64, time: u64) -> Result<()> {
    let mut bytes = [0; 16];
    let (left, right) = bytes.split_at_mut(8);
    left.copy_from_slice(&id.to_le_bytes());
    right.copy_from_slice(&time.to_le_bytes());
    match channel.send(&bytes) {
        Ok(16) => Ok(()),
        _ => Err(GUARD),
    }
}

impl observe::PatternWitness for Watch {
    fn opened(&self, request_id: &str, validation_id: usize) {
        let armed = (|| {
            let start = Instant::now();
            let time = ClockId::CLOCK_MONOTONIC.now().ok()?.num_nanoseconds();
            let id = u128::from_str_radix(request_id, 16).ok()?;
            self.slots.get(validation_id.checked_sub(1)?)?.start.set((start, id)).ok()?;
            send(&self.channel, validation_id as u64, u64::try_from(time).ok()?).ok()
        })();
        if armed.is_none() {
            self.lost.store(true, Ordering::Release);
        }
    }

    fn core(&self, request_id: &str, event: Observation) {
        match event {
            Observation::WorkerReleased(WorkerStage::Finalize) => self.release(request_id, WORKER),
            Observation::CapacityReleased => self.release(request_id, CORE),
            _ => {}
        }
    }

    fn admission(&self, request_id: &str, state: AdmissionState) {
        match state {
            AdmissionState::Released { .. } => self.release(request_id, INPUT),
            AdmissionState::Finished { .. } => self.release(request_id, SLOT),
            _ => {}
        }
    }
}

impl Watch {
    fn release(&self, request: &str, bit: u8) {
        let Ok(id) = u128::from_str_radix(request, 16) else { return };
        // A non-validating request (e.g. an invalid field) has no timer.
        if let Some((i, slot)) = self.slots.iter().enumerate().find(|(_, slot)|
            slot.start.get().is_some_and(|(_, active)| *active == id))
        {
            let before = slot.released.fetch_or(bit, Ordering::AcqRel);
            if before & bit != 0 || (before | bit == ALL && send(&self.channel, i as u64 + 1, 0).is_err()) {
                self.lost.store(true, Ordering::Release);
            }
        }
    }

    pub(super) async fn launch(masks: bool) -> Result<(Arc<Self>, Arc<observe::Observer>, Child)> {
        let (channel, peer) = UnixDatagram::pair().map_err(|_| GUARD)?;
        channel.set_nonblocking(true).map_err(|_| GUARD)?;
        send(&channel, 0, u64::from(std::process::id()))?;
        let mut child = Command::new(env!("CARGO_BIN_EXE_p2a-watchdog"))
            .env_clear().stdin(Stdio::from(OwnedFd::from(peer))).stdout(Stdio::piped())
            .stderr(Stdio::null()).kill_on_drop(true).spawn().map_err(|_| GUARD)?;
        // A failed handshake discards the connection. Never resume a
        // cancelled read or dispatch without the independent helper.
        let ready = timeout(Duration::from_secs(5), async {
            let mut byte = [0];
            child.stdout.take().ok_or(GUARD)?.read_exact(&mut byte).await.map_err(|_| GUARD)?;
            Ok::<_, Fault>(byte == *b"R")
        }).await;
        if !matches!(ready, Ok(Ok(true))) {
            return Self::terminate(child).await.and(Err(GUARD));
        }
        let slots = (0..50).map(|_| Slot::default()).collect();
        let guard = Arc::new(Self { channel, slots, lost: AtomicBool::new(false) });
        let observer = observe::Observer::configured(observe::Options {
            masks, patterns: Some(guard.clone()), ..observe::Options::default()
        });
        Ok((guard, observer, child))
    }

    async fn terminate(mut child: Child) -> Result<()> {
        let _ = child.start_kill();
        child.wait().await.map_err(|_| Fault::Fail("validation watchdog unreaped"))?;
        Ok(())
    }

    async fn finish(&self, mut child: Child) -> Result<()> {
        if send(&self.channel, 0, 0).is_ok()
            && let Ok(Ok(status)) = timeout(Duration::from_secs(5), child.wait()).await
        {
            return if status.success() && !self.lost.load(Ordering::Acquire) {
                Ok(())
            } else {
                Err(GUARD)
            };
        }
        Self::terminate(child).await?;
        Err(GUARD)
    }

    async fn intervene(&self) {
        loop {
            if self.lost.load(Ordering::Acquire) || self.slots.iter().any(|slot|
                slot.start.get().is_some_and(|(at, _)| at.elapsed() >= Duration::from_secs(15))
                    && slot.released.load(Ordering::Acquire) & WORKER == 0)
            {
                return;
            }
            sleep(Duration::from_millis(1)).await;
        }
    }

    pub(super) async fn run<T>(
        &self, ctx: &Context, observer: &Arc<observe::Observer>, profile: live::Profile,
        mut child: Child, run: impl AsyncFnOnce(&live::Live<'_>) -> Result<T>,
    ) -> Result<T> {
        let result = live::with_profile(ctx, observer.clone(), profile, async |service| {
            if child.try_wait().map_err(|_| GUARD)?.is_some() {
                return Err(GUARD);
            }
            // Child::wait is cancellation safe. Dropping outstanding private
            // clients requests cancellation. Never drop the daemon scope.
            tokio::select! {
                result = run(service) => result,
                _ = child.wait() => Err(GUARD),
                _ = self.intervene() => Err(GUARD),
            }
        }).await;
        // Keep the outer deadlines armed through shutdown, including when
        // the client or comparator failed. Do not hide a witnessed failure.
        let cleanup = self.finish(child).await;
        let workers = observer.snapshot().and_then(|snapshot| workers::check(&snapshot));
        match (result, cleanup, workers) {
            (Err(f @ Fault::Fail(_)), _, _) | (_, Err(f @ Fault::Fail(_)), _)
            | (_, _, Err(f @ Fault::Fail(_))) => Err(f),
            (outcome, closed, covered) => closed.and(covered).and(outcome),
        }
    }
}
