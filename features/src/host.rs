//! The host program (`p1-host`) as a scenario drives it: commands go in on
//! its standard input, one per line, and reports come back as JSON lines.
//!
//! Reports carry counts, process ids and state names only.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use crate::error::SupportError;
use crate::procs;

/// The argument that makes the host open a listening TCP socket.
pub const OPEN_LISTENER_FLAG: &str = "--open-listener";
/// Command: stream one short chat completion and report what arrived.
pub const COMMAND_GENERATE: &str = "generate";
/// Command: start a long generation, drop its stream and report the engine's
/// active requests.
pub const COMMAND_CANCEL: &str = "cancel";
/// Command: as [`COMMAND_CANCEL`], but keep the stream.
pub const COMMAND_CANCEL_KEEP: &str = "cancel-keep";
/// Report: the library handle was built.
pub const REPORT_STARTED: &str = "started";
/// Report: the library handle could not be built.
pub const REPORT_FAILED: &str = "failed";
/// Report: the outcome of [`COMMAND_GENERATE`].
pub const REPORT_GENERATED: &str = "generated";
/// Report: the outcome of a cancel command.
pub const REPORT_CANCELLED: &str = "cancelled";
/// Report: the handle was shut down.
pub const REPORT_STOPPED: &str = "stopped";

/// How long the host gets to end once its standard input closes.
const EXIT_GRACE: Duration = Duration::from_secs(30);

/// A running host program.
#[derive(Debug)]
pub struct Host {
    child: Child,
    pid: u32,
    stdin: Option<ChildStdin>,
    reports: Lines<BufReader<ChildStdout>>,
    /// Processes seen at or below the host; they are stopped with it.
    tree: Vec<u32>,
}

impl Host {
    /// Starts the host program `binary` with `home` as its RustySplash home.
    ///
    /// # Errors
    ///
    /// [`SupportError::Spawn`] where it cannot be started and
    /// [`SupportError::Pipes`] where it has no process id or pipes.
    pub fn start(binary: &Path, home: &Path, open_listener: bool) -> Result<Self, SupportError> {
        let mut command = Command::new(binary);
        if open_listener {
            command.arg(OPEN_LISTENER_FLAG);
        }
        let mut child = command
            .env("RUSTYSPLASH_HOME", home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .kill_on_drop(true)
            .spawn()
            .map_err(|source| SupportError::Spawn {
                program: binary.to_path_buf(),
                source,
            })?;
        let missing = SupportError::Pipes {
            process: "the host program",
        };
        let (Some(pid), Some(stdin), Some(stdout)) =
            (child.id(), child.stdin.take(), child.stdout.take())
        else {
            return Err(missing);
        };
        Ok(Self {
            child,
            pid,
            stdin: Some(stdin),
            reports: BufReader::new(stdout).lines(),
            tree: vec![pid],
        })
    }

    /// The host's process id.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// Sends one command line.
    ///
    /// # Errors
    ///
    /// [`SupportError::Exited`] where the host no longer reads commands.
    pub async fn command(&mut self, command: &str) -> Result<(), SupportError> {
        let gone = || SupportError::Exited {
            process: "the host program",
            expected: format!("it read the command {command}"),
            status: "its standard input is closed".to_owned(),
        };
        let stdin = self.stdin.as_mut().ok_or_else(gone)?;
        let line = format!("{command}\n");
        stdin.write_all(line.as_bytes()).await.map_err(|_| gone())?;
        stdin.flush().await.map_err(|_| gone())
    }

    /// Reads the host's next report and checks that it is the `expected` one.
    ///
    /// # Errors
    ///
    /// [`SupportError::HostStart`] for a `failed` report,
    /// [`SupportError::TimedOut`] where none comes in time,
    /// [`SupportError::Exited`] where the host's output ended and
    /// [`SupportError::Line`] for a line that is not the expected report.
    pub async fn report(&mut self, expected: &str, limit: Duration) -> Result<Value, SupportError> {
        let line = match tokio::time::timeout(limit, self.reports.next_line()).await {
            Err(_) => {
                return Err(SupportError::TimedOut {
                    process: "the host program",
                    expected: format!("reported {expected}"),
                    seconds: limit.as_secs(),
                });
            }
            Ok(Ok(Some(line))) => line,
            Ok(_) => {
                return Err(SupportError::Exited {
                    process: "the host program",
                    expected: format!("it reported {expected}"),
                    status: "its output ended".to_owned(),
                });
            }
        };
        let unexpected = SupportError::Line {
            process: "the host program",
            bytes: line.len(),
        };
        let Ok(report) = serde_json::from_str::<Value>(&line) else {
            return Err(unexpected);
        };
        match report.get("event").and_then(Value::as_str) {
            Some(event) if event == expected => Ok(report),
            Some(REPORT_FAILED) => Err(SupportError::HostStart {
                code: text_field(&report, "code").unwrap_or_else(|| "unknown".to_owned()),
            }),
            _ => Err(unexpected),
        }
    }

    /// Kills the host with SIGKILL and waits for it to end. What was below it
    /// is remembered, so that [`Host::stop`] still stops it.
    ///
    /// # Errors
    ///
    /// [`SupportError::Signal`] where the host cannot be killed.
    pub async fn kill(&mut self) -> Result<(), SupportError> {
        self.tree = procs::tree_pids(self.pid);
        self.child.kill().await.map_err(|error| SupportError::Signal {
            pid: self.pid,
            signal: "SIGKILL",
            reason: format!("{:?}", error.kind()),
        })
    }

    async fn close_input_and_wait(&mut self) -> bool {
        // Only LIB-3's explicit Host::kill reaps the child before stop. An
        // exited but unreaped host still has an id and must report its status.
        if self.child.id().is_none() {
            return true;
        }
        self.tree = procs::tree_pids(self.pid);
        drop(self.stdin.take());
        // Child::wait is cancellation safe. Keep the handle for stop_tree.
        match tokio::time::timeout(EXIT_GRACE, self.child.wait()).await {
            Ok(Ok(status)) if status.success() => return true,
            Ok(Ok(status)) => eprintln!("p1: host pid {} exited with {status}", self.pid),
            Ok(Err(error)) => {
                eprintln!("p1: host pid {} wait failed ({:?})", self.pid, error.kind());
            }
            Err(_) => eprintln!(
                "p1: host pid {} did not exit within {} seconds of EOF",
                self.pid,
                EXIT_GRACE.as_secs()
            ),
        }
        false
    }

    /// Close the host's input and stop its process tree. Count failed EOF
    /// shutdowns even when the fallback termination succeeds.
    pub async fn stop(mut self) -> usize {
        let failed = !self.close_input_and_wait().await;
        usize::from(failed) + procs::stop_tree(&mut self.child, self.pid, &self.tree).await
    }
}

/// A report's unsigned number field.
#[must_use]
pub fn number_field(report: &Value, name: &str) -> Option<u64> {
    report.get(name).and_then(Value::as_u64)
}

/// A report's text field.
#[must_use]
pub fn text_field(report: &Value, name: &str) -> Option<String> {
    report.get(name).and_then(Value::as_str).map(str::to_owned)
}

/// A report's true-or-false field.
#[must_use]
pub fn flag_field(report: &Value, name: &str) -> Option<bool> {
    report.get(name).and_then(Value::as_bool)
}
