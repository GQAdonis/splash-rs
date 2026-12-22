//! SCHEMA-1 outer watchdog. The only signal target is the original direct
//! parent of this isolated helper. There is no PID argument or network socket.
use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::process::ExitCode;
use std::time::Duration;

use nix::sys::signal::{Signal, kill};
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use nix::unistd::getppid;

fn read_word(channel: &mut UnixStream) -> io::Result<u64> {
    let mut bytes = [0; 8];
    channel.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn now() -> Option<u64> {
    u64::try_from(ClockId::CLOCK_MONOTONIC.now().ok()?.num_nanoseconds()).ok()
}

fn supervise() -> Option<()> {
    let parent = getppid();
    let mut channel = UnixStream::from(io::stdin().as_fd().try_clone_to_owned().ok()?);
    channel.peer_addr().ok()?;
    if parent.as_raw() <= 1 || read_word(&mut channel).ok()? != u64::try_from(parent.as_raw()).ok()? {
        return None;
    }
    now()?;
    let mut ready = io::stdout().lock();
    ready.write_all(b"R").ok()?;
    ready.flush().ok()?;
    loop {
        // No generation or engine startup time belongs to this timer.
        channel.set_read_timeout(None).ok()?;
        let start = read_word(&mut channel).ok()?;
        if start == u64::MAX {
            return Some(());
        }
        if start == 0 || start > now()? || getppid() != parent {
            return None;
        }
        let end = start.checked_add(20_000_000_000)?;
        loop {
            let remaining = end.saturating_sub(now()?);
            if remaining == 0 {
                // A worker that ignores disconnect at 15 s must not hold the
                // isolated command indefinitely. Host reconciliation is mandatory.
                if getppid() == parent {
                    let _ = kill(parent, Signal::SIGKILL);
                }
                return None;
            }
            channel.set_read_timeout(Some(Duration::from_nanos(remaining))).ok()?;
            match read_word(&mut channel) {
                Ok(0) if now()? <= end => break,
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {}
                _ => return None,
            }
        }
    }
}

fn main() -> ExitCode {
    if supervise().is_some() { ExitCode::SUCCESS } else { ExitCode::from(2) }
}
