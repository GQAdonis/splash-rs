//! Parent-only supervision. Both directions stay nonblocking while the
//! parser is alive, including the initial request and final EOF.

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
use nix::sys::wait::{WaitPidFlag, WaitStatus, waitpid};
use nix::unistd::Pid;

use super::{DocumentError, Request, Witness, WorkerEvent, wire};
use DocumentError::{Limit, Unavailable};

const PROFILE: &str = r#"(version 1)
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
) -> Result<Vec<u8>, DocumentError> {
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
    let clock = Clock { request, started: Instant::now() };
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
    let mut process = Process::start(&command)?;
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
    if !process.reaped {
        if let Some(observer) = witness {
            let _ = observer.send(WorkerEvent::Terminating { pid });
        }
        process.stop()?;
    }
    if let Some(observer) = witness.filter(|_| process.observed_exit) {
        observer.send(WorkerEvent::Reaped { pid, peak })?;
    }
    result
}

struct Clock<'a> {
    request: &'a Request<'a>,
    started: Instant,
}

impl Clock<'_> {
    fn check(&self) -> Result<(), DocumentError> {
        self.request.check()?;
        if self.started.elapsed() >= WALL {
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
struct Process {
    pid: Pid,
    input: Option<PipeWriter>,
    output: PipeReader,
    reaped: bool,
    observed_exit: bool,
    success: bool,
}

impl Process {
    fn id(&self) -> u32 {
        self.pid.as_raw() as u32
    }

    fn start(command: &[&str]) -> Result<Self, DocumentError> {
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
        let pid = posix_spawn(program.as_c_str(), &actions, &attributes, &argv, &env)
            .map_err(|_| Unavailable)?;
        Ok(Self {
            pid,
            input: Some(input),
            output,
            reaped: false,
            observed_exit: false,
            success: false,
        })
    }

    fn poll(&mut self) -> Result<(), DocumentError> {
        self.wait(Some(WaitPidFlag::WNOHANG))
    }

    fn wait(&mut self, flags: Option<WaitPidFlag>) -> Result<(), DocumentError> {
        while !self.reaped {
            match waitpid(self.pid, flags) {
                Ok(WaitStatus::StillAlive) => break,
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

    fn stop(&mut self) -> Result<(), DocumentError> {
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
