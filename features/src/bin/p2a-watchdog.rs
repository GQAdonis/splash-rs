//! SCHEMA-1 validation-only deadlines. Atomic datagrams keep concurrent
//! starts and releases separate. The sole signal target is our direct parent.
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixDatagram;
use std::process::ExitCode;
use std::time::Duration;

use nix::sys::signal::{Signal, kill};
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use nix::unistd::getppid;

fn receive(channel: &UnixDatagram) -> io::Result<(u64, u64)> {
    let mut bytes = [0; 17];
    if channel.recv(&mut bytes)? != 16 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let (id, time) = bytes.split_at(8);
    let word = |slice: &[u8]| slice.try_into().map(u64::from_le_bytes)
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData));
    Ok((word(id)?, word(&time[..8])?))
}

fn now() -> Option<u64> {
    u64::try_from(ClockId::CLOCK_MONOTONIC.now().ok()?.num_nanoseconds()).ok()
}

fn supervise() -> Option<()> {
    let parent = getppid();
    let channel = UnixDatagram::from(io::stdin().as_fd().try_clone_to_owned().ok()?);
    channel.peer_addr().ok()?;
    channel.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    if parent.as_raw() <= 1 || receive(&channel).ok()? != (0, u64::try_from(parent.as_raw()).ok()?) {
        return None;
    }
    now()?;
    let mut ready = io::stdout().lock();
    ready.write_all(b"R").ok()?;
    ready.flush().ok()?;
    let mut deadlines = BTreeMap::<u64, u64>::new();
    while getppid() == parent {
        // A datagram peer has no EOF. Notice an orphan even with no timers.
        let deadline = deadlines.values().copied().min().unwrap_or(u64::MAX);
        let remaining = deadline.saturating_sub(now()?);
        if remaining != 0 {
            let pause = Duration::from_nanos(remaining).min(Duration::from_millis(250));
            channel.set_read_timeout(Some(pause)).ok()?;
            let event = match receive(&channel) {
                Ok(pair) => pair,
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => continue,
                Err(_) => return None,
            };
            let at = now()?;
            if at < deadline {
                match event {
                    (0, 0) => return deadlines.is_empty().then_some(()),
                    (1..=50, 0) => { deadlines.remove(&event.0)?; }
                    (id @ 1..=50, start) if start <= at => {
                        if deadlines.insert(id, start.checked_add(20_000_000_000)?).is_some() {
                            return None;
                        }
                    }
                    _ => return None,
                }
                continue;
            }
        }
        // Parent death closes the owned supervisor pipes. The independent
        // host must reconcile processes, listeners and incomplete evidence.
        if getppid() == parent {
            let _ = kill(parent, Signal::SIGKILL);
        }
        return None;
    }
    None
}

fn main() -> ExitCode {
    if supervise().is_some() { ExitCode::SUCCESS } else { ExitCode::from(2) }
}
