//! A dedicated supervisor owns exactly one sandboxed validator. The host
//! retains the input pipe until exit. Closing it cancels the invocation even
//! while the matcher is CPU bound or the host runtime is shutting down.

use std::io::{self, Read, Write};
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use nix::poll::{PollFd, PollFlags, poll};
use nix::sys::resource::{Resource, UsageWho, getrlimit, getrusage, setrlimit};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::trace::{PatternReport, Trace, monotonic};
use super::ResponseValidator;
use crate::ChatError;
use crate::document::supervisor::{Process, PROFILE};
use crate::pattern::{Budget, Observer, PatternLimits};

const BINARY: &str = "rustysplash-validation-worker";
const MEMORY: u64 = 512 << 20;
const GUARD: Duration = Duration::from_secs(15);
const RELEASE: Duration = Duration::from_secs(2);
const PAUSE: Duration = Duration::from_micros(250);
// At most 1024 numeric observations, plus the supervisor's fixed trailer.
const MAX_REPLY: usize = 1 << 20;

/// Process observations for one invocation. All times are absolute monotonic
/// nanoseconds. Correlate both creation intervals with the host's OS witness.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum ValidationEvent {
    /// Host created the disposable supervisor.
    Supervisor { pid: u32, before_ns: u64, after_ns: u64 },
    /// Supervisor created its sole child, before any request bytes were sent.
    Launched { pid: u32, before_ns: u64, after_ns: u64 },
    /// Host closed the supervisor's input on cancellation or timeout.
    Stopping { pid: u32, expired: bool },
    /// The supervisor waited for its child and read Darwin's child peak.
    /// This does not establish that the OS enforced a hard memory limit.
    Reaped { pid: u32, peak_bytes: u64, reaped_ns: u64, success: bool, intervened: bool },
    /// Host observed the supervisor exit.
    Released { pid: u32, reaped_ns: u64, success: bool },
}

#[derive(Serialize, Deserialize)]
struct Reply {
    pid: u32,
    valid: bool,
    report: Option<PatternReport>,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn read_word(input: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 8];
    input.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn executable() -> io::Result<PathBuf> {
    let current = std::env::current_exe()?.canonicalize()?;
    let dir = current.parent().ok_or_else(invalid)?;
    let dir = if dir.ends_with("target/debug/deps") {
        dir.parent().ok_or_else(invalid)?
    } else {
        dir
    };
    let path = dir.join(BINARY);
    if !path.symlink_metadata()?.is_file() {
        return Err(invalid());
    }
    Ok(path)
}

/// Entry point for the installed sibling executable. No caller-controlled
/// file, command, network address or environment is used for validation.
pub fn run() -> ExitCode {
    let result = match std::env::args_os().nth(1).as_deref() {
        None => supervise(),
        Some(mode) if mode == "--validate" => validate(),
        _ => Err(invalid()),
    };
    if result.is_ok() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn limits() -> io::Result<()> {
    if !cfg!(target_os = "macos") {
        return Err(invalid());
    }
    setrlimit(Resource::RLIMIT_CORE, 0, 0)?;
    // Darwin's address space limit alone cannot prove containment. The
    // boundary additionally requires independently enforced host isolation.
    for (resource, bound) in [(Resource::RLIMIT_AS, MEMORY), (Resource::RLIMIT_CPU, GUARD.as_secs())] {
        let (soft, hard) = getrlimit(resource)?;
        setrlimit(resource, soft.min(bound), hard.min(bound))?;
    }
    Ok(())
}

fn validate() -> io::Result<()> {
    limits()?;
    let mut input = io::stdin().lock();
    let timeout = read_word(&mut input)?;
    let cpu = read_word(&mut input)?;
    let limits = PatternLimits::new(timeout, cpu).map_err(|_| invalid())?;
    let instrument = read_word(&mut input)?;
    let schema_len = read_word(&mut input)?;
    let answer_len = read_word(&mut input)?;
    if instrument > 1 || schema_len.saturating_add(answer_len) >= MEMORY {
        return Err(invalid());
    }
    let mut schema = vec![0; usize::try_from(schema_len).map_err(|_| invalid())?];
    input.read_exact(&mut schema)?;
    let parsed: Value = serde_json::from_slice(&schema).map_err(|_| invalid())?;
    drop(schema);
    let mut validator = ResponseValidator::compile(&parsed).map_err(|_| invalid())?;
    drop(parsed);
    let mut bytes = vec![0; usize::try_from(answer_len).map_err(|_| invalid())?];
    input.read_exact(&mut bytes)?;
    drop(input);
    let text = String::from_utf8(bytes).map_err(|_| invalid())?;
    let trace = (instrument == 1).then(|| Arc::new(Trace::new(&text)));
    let budget = match &trace {
        Some(trace) => Budget::observed(limits, trace.clone()),
        None => Budget::new(limits),
    };
    let valid = validator.validate(&text, budget).is_ok();
    drop(validator);
    drop(text);
    let report = trace.map(|trace| trace.report());
    let reply = Reply { pid: std::process::id(), valid, report };
    let raw = serde_json::to_vec(&reply).map_err(|_| invalid())?;
    let mut output = io::stdout().lock();
    output.write_all(&raw)?;
    output.flush()
}

// Wait independently of the host executor. The validator alone reads the
// input. The supervisor watches for hangup without consuming any bytes.
fn wait(child: &mut Child, started: Instant) -> io::Result<bool> {
    let stdin = io::stdin();
    let watch = PollFd::new(stdin.as_fd(), PollFlags::empty());
    let mut fds = [watch];
    while started.elapsed() < GUARD {
        if let Some(status) = child.try_wait()? {
            return Ok(status.success());
        }
        if poll(&mut fds, 1_u16)? != 0 {
            return Err(invalid());
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}

fn supervise() -> io::Result<()> {
    let started = Instant::now();
    limits()?;
    let path = std::env::current_exe()?.canonicalize()?;
    let worker = path.to_str().ok_or_else(invalid)?;
    let mut command = Command::new("/usr/bin/sandbox-exec");
    command.env_clear()
        .arg(format!("-DWORKER={worker}"))
        .args(["-p", PROFILE, "--", worker, "--validate"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::null());
    let before = monotonic()?;
    let mut child = command.spawn()?;
    let pid = child.id();
    let mut output = io::stdout().lock();
    // The host waits for this record before sending even the length words.
    // Only the child writes during validation. The trailer follows its exit.
    let status = (|| {
        for word in [u64::from(pid), before, monotonic()?] {
            output.write_all(&word.to_le_bytes())?;
        }
        output.flush()?;
        wait(&mut child, started)
    })();
    let intervened = status.is_err();
    if intervened {
        let _ = child.kill();
    }
    // try_wait caches a completed status. On interruption this is the
    // blocking reap, including a race between a normal exit and kill.
    child.wait()?;
    let reaped = monotonic()?;
    // No previous children, concurrent children, or samples from the model
    // process. A missing kernel peak is never interpreted as zero usage.
    let peak = getrusage(UsageWho::RUSAGE_CHILDREN)
        .ok().and_then(|r| u64::try_from(r.max_rss()).ok()).unwrap_or_default();
    let success = matches!(status, Ok(true));
    for word in [u64::from(pid), peak, reaped, u64::from(success), u64::from(intervened)] {
        output.write_all(&word.to_le_bytes())?;
    }
    output.flush()
}

fn pending(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::Interrupted | io::ErrorKind::WouldBlock)
}

struct Session<'a> {
    process: Process,
    started: Instant,
    cancelled: &'a dyn Fn() -> bool,
    observe: &'a dyn Fn(ValidationEvent),
    stopping: Option<Instant>,
}

impl Session<'_> {
    fn stop(&mut self) {
        if self.stopping.is_none() {
            self.stopping = Some(Instant::now());
            drop(self.process.input.take());
            (self.observe)(ValidationEvent::Stopping {
                pid: self.process.id(),
                expired: self.started.elapsed() >= GUARD,
            });
        }
    }

    fn tick(&mut self) -> io::Result<()> {
        if self.started.elapsed() >= GUARD || (self.cancelled)() {
            self.stop();
        }
        if self.stopping.is_some_and(|at| at.elapsed() >= RELEASE) {
            return Err(io::ErrorKind::TimedOut.into());
        }
        Ok(())
    }

    fn launch(&mut self) -> io::Result<u32> {
        let mut header = [0; 24];
        let mut rest = header.as_mut_slice();
        while !rest.is_empty() {
            self.tick()?;
            match self.process.output.read(rest) {
                Ok(0) => return Err(invalid()),
                Ok(n) => rest = rest.get_mut(n..).ok_or_else(invalid)?,
                Err(error) if pending(&error) => thread::sleep(PAUSE),
                Err(error) => return Err(error),
            }
        }
        let mut data = header.as_slice();
        let pid = u32::try_from(read_word(&mut data)?).map_err(|_| invalid())?;
        let before_ns = read_word(&mut data)?;
        let after_ns = read_word(&mut data)?;
        if pid == 0 || pid == self.process.id() || after_ns < before_ns {
            return Err(invalid());
        }
        (self.observe)(ValidationEvent::Launched { pid, before_ns, after_ns });
        Ok(pid)
    }

    fn send(&mut self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            self.tick()?;
            let input = self.process.input.as_mut().ok_or_else(invalid)?;
            match input.write(bytes) {
                Ok(0) => return Err(invalid()),
                Ok(n) => bytes = bytes.get(n..).ok_or_else(invalid)?,
                Err(error) if pending(&error) => thread::sleep(PAUSE),
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn receive(&mut self) -> io::Result<Vec<u8>> {
        let mut raw = Vec::new();
        let mut buf = [0; 16 * 1024];
        let mut overflow = false;
        loop {
            self.tick()?;
            match self.process.output.read(&mut buf) {
                Ok(0) => break,
                Ok(n) if !overflow && raw.len() + n <= MAX_REPLY => {
                    raw.extend_from_slice(buf.get(..n).ok_or_else(invalid)?);
                }
                Ok(_) => {
                    // Drain without allocating while the supervisor reaps.
                    overflow = true;
                    self.stop();
                }
                Err(error) if pending(&error) => thread::sleep(PAUSE),
                Err(error) => return Err(error),
            }
        }
        while !self.process.reaped {
            self.tick()?;
            self.process.poll().map_err(|_| invalid())?;
            if !self.process.reaped {
                thread::sleep(PAUSE);
            }
        }
        if overflow { Err(invalid()) } else { Ok(raw) }
    }

    fn shutdown(&mut self) -> io::Result<()> {
        self.stop();
        while !self.process.reaped && self.tick().is_ok() {
            self.process.poll().map_err(|_| invalid())?;
            if !self.process.reaped {
                thread::sleep(PAUSE);
            }
        }
        // A forced supervisor exit never provides proof of child cleanup.
        if !self.process.reaped {
            self.process.stop().map_err(|_| invalid())?;
        }
        Ok(())
    }

    fn receipt(&self, worker: u32, bytes: &[u8]) -> io::Result<Reply> {
        // The supervisor appends exactly five little-endian words after
        // waiting. A partial or failed worker write cannot supply this trailer.
        let offset = bytes.len().checked_sub(40).ok_or_else(invalid)?;
        let (reply, mut trailer) = bytes.split_at_checked(offset).ok_or_else(invalid)?;
        let pid = u32::try_from(read_word(&mut trailer)?).map_err(|_| invalid())?;
        let peak_bytes = read_word(&mut trailer)?;
        let reaped_ns = read_word(&mut trailer)?;
        let success = read_word(&mut trailer)? == 1;
        let intervened = read_word(&mut trailer)? != 0;
        if pid != worker || !self.process.success {
            return Err(invalid());
        }
        (self.observe)(ValidationEvent::Reaped { pid, peak_bytes, reaped_ns, success, intervened });
        if !success || intervened || !(1..MEMORY).contains(&peak_bytes) {
            return Err(invalid());
        }
        let data: Reply = serde_json::from_slice(reply).map_err(|_| invalid())?;
        if data.pid != worker || data.report.as_ref().is_some_and(|r| r.pid != worker) {
            return Err(invalid());
        }
        Ok(data)
    }
}

pub(crate) fn check(
    schema: &[u8],
    answer: &str,
    limits: PatternLimits,
    cancelled: impl Fn() -> bool,
    patterns: Option<&dyn Observer>,
    observe: impl Fn(ValidationEvent),
) -> Result<(), ChatError> {
    let failed = || ChatError::OutputValidationFailed;
    let started = Instant::now();
    let path = executable().map_err(|_| failed())?;
    if cancelled() || started.elapsed() >= GUARD {
        return Err(failed());
    }
    let before_ns = monotonic().map_err(|_| failed())?;
    let process = Process::start(&[path.to_str().ok_or_else(failed)?]).map_err(|_| failed())?;
    let pid = process.id();
    let after_ns = monotonic().map_err(|_| failed())?;
    observe(ValidationEvent::Supervisor { pid, before_ns, after_ns });
    let mut session = Session {
        process,
        started,
        cancelled: &cancelled,
        observe: &observe,
        stopping: None,
    };
    let worker = session.launch();
    let sent = worker.as_ref().is_ok_and(|_| {
        let words = [
            limits.match_timeout_us(), limits.cpu_budget_us(), u64::from(patterns.is_some()),
            schema.len() as u64, answer.len() as u64,
        ];
        words.iter().all(|n| session.send(&n.to_le_bytes()).is_ok())
            && session.send(schema).is_ok()
            && session.send(answer.as_bytes()).is_ok()
    });
    // Never retry a partial request. Close the writer and keep draining so
    // the supervisor can report cancellation, kernel accounting and reap.
    if !sent {
        session.stop();
    }
    let received = session.receive();
    if received.is_err() && !session.process.reaped {
        session.shutdown().map_err(|_| failed())?;
    }
    let reaped_ns = monotonic().map_err(|_| failed())?;
    let receipt = worker.and_then(|id| received.and_then(|bytes| session.receipt(id, &bytes)));
    if session.process.observed_exit {
        observe(ValidationEvent::Released { pid, reaped_ns, success: session.process.success });
    }
    let reply = receipt.map_err(|_| failed())?;
    if let (Some(observer), Some(report)) = (patterns, &reply.report) {
        observer.measured(report);
    }
    if !sent || !reply.valid || session.stopping.is_some() || cancelled() || started.elapsed() >= GUARD {
        return Err(failed());
    }
    Ok(())
}
