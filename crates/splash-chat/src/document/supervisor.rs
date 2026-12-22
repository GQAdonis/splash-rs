//! Parent-only supervision. Both directions stay nonblocking while the
//! parser is alive, including the initial request and final EOF.

use std::cell::Cell;
use std::ffi::CString;
use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::sync::{Mutex, TryLockError};
use std::thread;
use std::time::{Duration, Instant};

use nix::errno::Errno;
use nix::fcntl::{FcntlArg, OFlag, fcntl};
use nix::spawn::{PosixSpawnAttr, PosixSpawnFileActions, PosixSpawnFlags, posix_spawn};
use nix::sys::signal::{Signal, kill};
use nix::sys::stat::Mode;
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::Pid;

use super::{DocumentError, Intervention, Request, Witness, WorkerEvent, wire};
use DocumentError::{Limit, Unavailable};

pub(crate) const PROFILE: &str = r#"(version 1)
(deny default)
(deny process-info* file-map-executable)
(allow process-info* (target self))
(allow process-exec (literal (param "WORKER")))
(allow file-read-metadata (literal "/"))
(allow file-read* file-map-executable
  (literal (param "WORKER"))
  (subpath "/usr/lib")
  (subpath "/System/Library"))
(allow sysctl-read
  (sysctl-name "hw.machine")
  (sysctl-name "hw.pagesize")
  (sysctl-name "hw.ncpu")
  (sysctl-name "kern.osrelease"))
"#;

const WALL: Duration = Duration::from_secs(30);
const SAMPLE: Duration = Duration::from_millis(10);
const PAUSE: Duration = Duration::from_micros(250);
static RENDER: Mutex<()> = Mutex::new(());

pub(super) fn run(
    request: &Request<'_>,
    pdf: &[u8],
    limits: &wire::Limits,
    witness: Option<&Witness>,
) -> Result<(u32, Vec<u8>), DocumentError> {
    // The upstream renderer serializes workers. Queue time counts against
    // the request deadline, not the disposable process's own wall budget.
    let _slot = loop {
        request.check()?;
        match RENDER.try_lock() {
            Ok(slot) => break slot,
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(2)),
            Err(TryLockError::Poisoned(_)) => return Err(Unavailable),
        }
    };
    let clock = Clock { request, started: Instant::now(), expired: Cell::new(None) };
    let executable = std::env::current_exe()?.canonicalize()?;
    let directory = executable.parent().ok_or(Unavailable)?;
    // Cargo puts integration hosts under target/debug/deps and binary
    // artifacts directly under target/debug. Installed hosts use siblings.
    let directory = if directory.ends_with("target/debug/deps") {
        directory.parent().ok_or(Unavailable)?
    } else {
        directory
    };
    let worker = directory.join("rustysplash-document-worker");
    if !worker.symlink_metadata()?.is_file() {
        return Err(Unavailable);
    }
    let path = worker.to_str().ok_or(Unavailable)?;
    let command = [
        "/usr/bin/sandbox-exec",
        &format!("-DWORKER={path}"),
        "-p",
        PROFILE,
        "--",
        path,
    ];
    let mut process = Process::spawn(&command, witness)?;
    let pid = process.id();
    let mut supervisor = Supervisor {
        clock,
        process: &mut process,
        peak: 0,
        sampled: None,
        footprint: None,
    };
    let result = supervisor.exchange(pdf, limits, witness);
    let peak = supervisor.peak;
    let expired = supervisor.clock.expired.get();
    // Delivery errors must not skip termination or wait.
    let expiry = match (witness, expired) {
        (Some(observer), Some(elapsed)) => {
            observer.send(WorkerEvent::Expired { pid, elapsed, limit: WALL })
        }
        _ => Ok(()),
    };
    if !process.reaped {
        let notice = witness.map(|observer| observer.send(WorkerEvent::Terminating { pid }));
        process.stop()?;
        if let Some(notice) = notice {
            notice?;
        }
    }
    if let Some(observer) = witness.filter(|_| process.observed_exit) {
        observer.send(WorkerEvent::Reaped { pid, peak })?;
    }
    expiry?;
    result.map(|raw| (pid, raw))
}

struct Clock<'a> {
    request: &'a Request<'a>,
    started: Instant,
    expired: Cell<Option<Duration>>,
}

impl Clock<'_> {
    fn check(&self) -> Result<(), DocumentError> {
        self.request.check()?;
        let elapsed = self.started.elapsed();
        if elapsed >= WALL {
            self.expired.set(Some(elapsed));
            return Err(Limit);
        }
        Ok(())
    }
}

struct Supervisor<'a> {
    process: &'a mut Process,
    clock: Clock<'a>,
    peak: u64,
    sampled: Option<Instant>,
    footprint: Option<Instant>,
}

impl Supervisor<'_> {
    fn exchange(
        &mut self,
        pdf: &[u8],
        limits: &wire::Limits,
        witness: Option<&Witness>,
    ) -> Result<Vec<u8>, DocumentError> {
        let pid = self.process.id();
        if let Some(observer) = witness {
            observer.send(WorkerEvent::Launched { pid })?;
            if observer.0.intervention == Intervention::Deny {
                // Never release any input if the kernel failed to refuse spawn.
                return Err(Unavailable);
            }
        }
        self.send(&wire::hello(witness)?)?;
        let mut receipt = [0; 16];
        let mut remaining = receipt.as_mut_slice();
        while !remaining.is_empty() {
            let n = self.read(remaining)?;
            if n == 0 {
                return Err(Unavailable);
            }
            remaining = remaining.get_mut(n..).ok_or(Unavailable)?;
        }
        wire::receipt(&receipt, pid, witness)?;
        // Always establish both measurements on the actual worker, even
        // if the launcher's first sample was before its exec.
        self.sampled = None;
        self.footprint = None;
        self.tick()?;
        if self.process.reaped {
            return Err(Unavailable);
        }
        if let Some(observer) = witness {
            if observer.0.intervention == Intervention::Hold {
                return self.hold(observer);
            }
            observer.send(WorkerEvent::Released { pid })?;
        }
        self.send(&wire::header(limits, pdf.len())?)?;
        self.send(pdf)?;
        drop(self.process.input.take());

        let mut output = Vec::new();
        let mut buffer = [0; 32 * 1024];
        let cap = wire::MAX_OUTPUT - receipt.len();
        loop {
            let n = self.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            if n > cap - output.len() {
                return Err(Limit);
            }
            output.extend_from_slice(buffer.get(..n).ok_or(Unavailable)?);
        }
        while !self.process.reaped {
            self.tick()?;
            thread::sleep(PAUSE);
        }
        self.clock.check()?;
        if !self.process.success {
            // Startup already succeeded. A nonzero exit while decoding a
            // document is a processing failure, as in the source worker.
            return Err(DocumentError::Invalid);
        }
        Ok(output)
    }

    // No PDF header or body has been written. Only the owned, unreaped PID
    // whose private handshake just succeeded can be stopped. Continue the
    // ordinary wall, cancellation, memory and exit checks during the hold.
    fn hold(&mut self, observer: &Witness) -> Result<Vec<u8>, DocumentError> {
        kill(self.process.pid, Signal::SIGSTOP).map_err(|_| Unavailable)?;
        while !self.process.stopped {
            self.tick()?;
            self.process.wait(Some(WaitPidFlag::WNOHANG | WaitPidFlag::WUNTRACED))?;
            if self.process.reaped {
                return Err(Unavailable);
            }
            thread::sleep(PAUSE);
        }
        observer.send(WorkerEvent::Held { pid: self.process.id() })?;
        loop {
            self.tick()?;
            if self.process.reaped || !self.process.stopped {
                return Err(Unavailable);
            }
            thread::sleep(PAUSE);
        }
    }

    fn send(&mut self, mut bytes: &[u8]) -> Result<(), DocumentError> {
        while !bytes.is_empty() {
            self.tick()?;
            let input = self.process.input.as_mut().ok_or(Unavailable)?;
            match input.write(bytes) {
                Ok(0) => return Err(Unavailable),
                Ok(n) => bytes = bytes.get(n..).ok_or(Unavailable)?,
                Err(e) if pending(&e) => thread::sleep(PAUSE),
                Err(_) => return Err(Unavailable),
            }
        }
        Ok(())
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, DocumentError> {
        loop {
            self.tick()?;
            match self.process.output.read(into) {
                Ok(n) => return Ok(n),
                Err(e) if pending(&e) => thread::sleep(PAUSE),
                Err(_) => return Err(Unavailable),
            }
        }
    }

    fn tick(&mut self) -> Result<(), DocumentError> {
        self.clock.check()?;
        self.process.poll()?;
        if self.process.reaped || self.sampled.is_some_and(|last| last.elapsed() < SAMPLE) {
            return Ok(());
        }
        let pid = self.process.id().to_string();
        let result = self.measure(&pid);
        if let Err(error) = result {
            // The child may have exited while the host sampled its PID.
            self.process.poll()?;
            if !self.process.reaped || error != Unavailable {
                return Err(error);
            }
        }
        self.clock.check()
    }

    fn measure(&mut self, pid: &str) -> Result<(), DocumentError> {
        // Darwin RLIMIT_AS is advisory. ps reports resident KiB. Also
        // measure physical footprint, including compressed memory, via
        // Darwin top's MEM field. Neither tool receives command arguments
        // from the request or emits process arguments or environment.
        let rss = sample(&self.clock, &["/bin/ps", "-p", pid, "-o", "rss="])?;
        let kib = rss.trim().parse::<u64>().map_err(|_| Unavailable)?;
        self.account(kib.checked_mul(1024).ok_or(Limit)?)?;
        self.sampled = Some(Instant::now());
        if self.footprint.is_none_or(|last| last.elapsed() >= Duration::from_millis(100)) {
            let output = sample(&self.clock, &[
                "/usr/bin/top", "-l", "1", "-pid", pid, "-stats", "pid,mem",
            ])?;
            let quantity = output.lines().find_map(|line| {
                let mut fields = line.split_whitespace();
                if fields.next()? != pid {
                    return None;
                }
                fields.next()
            }).ok_or(Unavailable)?;
            self.account(footprint(quantity)?)?;
            self.footprint = Some(Instant::now());
        }
        Ok(())
    }

    fn account(&mut self, bytes: u64) -> Result<(), DocumentError> {
        self.peak = self.peak.max(bytes);
        if bytes >= wire::MAX_MEMORY_BYTES as u64 {
            return Err(Limit);
        }
        if bytes == 0 {
            return Err(Unavailable);
        }
        Ok(())
    }
}

fn footprint(value: &str) -> Result<u64, DocumentError> {
    let value = value.trim_end_matches(['+', '-', 'B']);
    let (number, factor) = if let Some(n) = value.strip_suffix('K') {
        (n, 1024.0)
    } else if let Some(n) = value.strip_suffix('M') {
        (n, 1024.0 * 1024.0)
    } else if let Some(n) = value.strip_suffix('G') {
        (n, 1024.0 * 1024.0 * 1024.0)
    } else {
        (value, 1.0)
    };
    let bytes = number.parse::<f64>().map_err(|_| Unavailable)? * factor;
    if !bytes.is_finite() || bytes <= 0.0 {
        return Err(Unavailable);
    }
    Ok(bytes.ceil() as u64)
}

fn pending(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted)
}

fn sample(clock: &Clock<'_>, command: &[&str]) -> Result<String, DocumentError> {
    let mut tool = Process::start(command)?;
    drop(tool.input.take());
    let started = Instant::now();
    let mut raw = Vec::new();
    let mut buf = [0; 4096];
    loop {
        clock.check()?;
        // A wedged measurement cannot leave a running parser unsupervised.
        if started.elapsed() > Duration::from_millis(500) {
            return Err(Unavailable);
        }
        match tool.output.read(&mut buf) {
            Ok(0) => {
                tool.poll()?;
                if tool.reaped {
                    break;
                }
                thread::sleep(PAUSE);
            }
            Ok(n) if raw.len() + n <= 16 * 1024 => {
                raw.extend_from_slice(buf.get(..n).ok_or(Unavailable)?);
            }
            Err(e) if pending(&e) => thread::sleep(PAUSE),
            _ => return Err(Unavailable),
        }
    }
    if !tool.success {
        return Err(Unavailable);
    }
    String::from_utf8(raw).map_err(|_| Unavailable)
}

/// Own each PID until wait confirms exit, including the measurement tools.
pub(crate) struct Process {
    pid: Pid,
    stopped: bool,
    pub(crate) input: Option<PipeWriter>,
    pub(crate) output: PipeReader,
    pub(crate) reaped: bool,
    pub(crate) observed_exit: bool,
    pub(crate) success: bool,
}

impl Process {
    pub(crate) fn id(&self) -> u32 {
        self.pid.as_raw() as u32
    }

    pub(crate) fn start(command: &[&str]) -> Result<Self, DocumentError> {
        Self::spawn(command, None)
    }

    fn spawn(command: &[&str], witness: Option<&Witness>) -> Result<Self, DocumentError> {
        let argv = command.iter()
            .map(|arg| CString::new(*arg).map_err(|_| Unavailable))
            .collect::<Result<Vec<_>, _>>()?;
        let program = argv.first().ok_or(Unavailable)?;
        let (source, input) = io::pipe()?;
        let (output, destination) = io::pipe()?;
        nonblocking(&input)?;
        nonblocking(&output)?;
        let null = std::fs::File::options().write(true).open("/dev/null")?;
        let mut actions = PosixSpawnFileActions::init().map_err(|_| Unavailable)?;
        let mut attributes = PosixSpawnAttr::init().map_err(|_| Unavailable)?;
        // Close arbitrary descriptors inherited from an embedding host,
        // even those that the host did not mark close-on-exec.
        attributes.set_flags(cloexec()?).map_err(|_| Unavailable)?;
        if let Some(guard) = witness.and_then(|target| target.0.launch_guard.as_deref()) {
            // Ask the kernel to open a private mode-000 file as part of this
            // single spawn. Keep both the launcher and the profile fixed.
            // Even an unexpected success is overwritten by the normal dup2.
            let flags = OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK;
            actions.add_open(0, guard, flags, Mode::empty()).map_err(|_| Unavailable)?;
        }
        for (fd, to) in [
            (source.as_raw_fd(), 0),
            (destination.as_raw_fd(), 1),
            (null.as_raw_fd(), 2),
        ] {
            if fd < 3 {
                return Err(Unavailable);
            }
            actions.add_dup2(fd, to).map_err(|_| Unavailable)?;
        }
        let env: [CString; 0] = [];
        let pid = match posix_spawn(program.as_c_str(), &actions, &attributes, &argv, &env) {
            Ok(pid) => pid,
            Err(error) => {
                if let Some(observer) = witness {
                    observer.send(WorkerEvent::LaunchError { errno: error as i32 })?;
                }
                return Err(Unavailable);
            }
        };
        Ok(Self {
            pid,
            stopped: false,
            input: Some(input),
            output,
            reaped: false,
            observed_exit: false,
            success: false,
        })
    }

    pub(crate) fn poll(&mut self) -> Result<(), DocumentError> {
        let mut flags = WaitPidFlag::WNOHANG;
        if self.stopped {
            flags |= WaitPidFlag::WCONTINUED;
        }
        self.wait(Some(flags))
    }

    fn wait(&mut self, flags: Option<WaitPidFlag>) -> Result<(), DocumentError> {
        while !self.reaped {
            match waitpid(self.pid, flags) {
                Ok(WaitStatus::StillAlive) => break,
                Ok(WaitStatus::Stopped(_, Signal::SIGSTOP)) => {
                    self.stopped = true;
                    break;
                }
                Ok(WaitStatus::Continued(_)) => {
                    self.stopped = false;
                    break;
                }
                Ok(WaitStatus::Exited(_, code)) => {
                    self.reaped = true;
                    self.observed_exit = true;
                    self.success = code == 0;
                }
                Ok(WaitStatus::Signaled(..)) => {
                    self.reaped = true;
                    self.observed_exit = true;
                }
                Err(Errno::EINTR) => continue,
                Err(Errno::ECHILD) => {
                    // Never signal a numeric PID after losing child ownership.
                    self.reaped = true;
                    return Err(Unavailable);
                }
                _ => return Err(Unavailable),
            }
        }
        Ok(())
    }

    pub(crate) fn stop(&mut self) -> Result<(), DocumentError> {
        drop(self.input.take());
        self.poll()?;
        if !self.reaped {
            match kill(self.pid, Signal::SIGKILL) {
                Ok(()) | Err(Errno::ESRCH) => {}
                Err(_) => return Err(Unavailable),
            }
            self.wait(None)?;
        }
        Ok(())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if !self.reaped {
            let _ = self.stop();
        }
    }
}

fn nonblocking(fd: &impl AsFd) -> io::Result<()> {
    let flags = OFlag::from_bits_retain(fcntl(fd, FcntlArg::F_GETFL)?);
    fcntl(fd, FcntlArg::F_SETFL(flags | OFlag::O_NONBLOCK))?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn cloexec() -> Result<PosixSpawnFlags, DocumentError> {
    Ok(PosixSpawnFlags::from_bits_retain(nix::libc::POSIX_SPAWN_CLOEXEC_DEFAULT))
}

#[cfg(not(target_os = "macos"))]
fn cloexec() -> Result<PosixSpawnFlags, DocumentError> {
    Err(Unavailable)
}
