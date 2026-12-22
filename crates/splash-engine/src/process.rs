//! The engine child process and the two tasks on its pipes.

use std::os::unix::process::ExitStatusExt;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use nix::sys::signal::{Signal as UnixSignal, kill};
use nix::unistd::Pid;
use splash_protocol::{Event, Frame, FrameDecoder, ProtocolError};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep, timeout, timeout_at};

use crate::budgets::{STOP, WRITE_PROGRESS};
use crate::config::EngineConfig;
use crate::error::EngineError;
use crate::observation::Outbound;
use crate::shutdown::Stop;

/// Tells the engine to act on SIGTERM and SIGINT only when its parent sent
/// them, as upstream's server sets it (`server/runtime.py` `_spawn`).
const STOPPED_BY_PARENT: &str = "SPLASH_ENGINE_STOPPED_BY_PARENT";
/// Bytes asked of stdout in one read.
const READ_CHUNK_BYTES: usize = 64 * 1024;
/// Encoded frames waiting for the writer task.
const WRITER_QUEUE_FRAMES: usize = 16;
/// Decoded events waiting for the supervisor.
const SIGNAL_QUEUE: usize = 256;

/// What the reader and writer tasks tell the supervisor.
#[derive(Debug)]
pub(crate) enum ProcessSignal {
    /// A decoded engine event.
    Event(Event, Frame, Instant),
    /// stdout reached its end; `truncated` is set when it ended inside a frame.
    OutputEnded { truncated: Option<ProtocolError> },
    /// stdout carried a frame the codec refuses.
    OutputInvalid(ProtocolError),
    /// Reading stdout failed.
    ReadFailed(std::io::ErrorKind),
    /// Writing a frame to stdin failed.
    WriteFailed(std::io::ErrorKind),
    /// A frame write did not finish within the write-progress budget.
    WriteStalled,
}

impl ProcessSignal {
    /// The event, or why the engine's pipes can no longer be used.
    pub(crate) fn into_event(self) -> Result<(Event, Frame, Instant), EngineError> {
        let io = |message: String| EngineError::Io { message };
        let protocol = |error: ProtocolError| EngineError::Protocol {
            message: error.to_string(),
        };
        match self {
            Self::Event(event, frame, at) => Ok((event, frame, at)),
            Self::OutputEnded { truncated: None } => {
                Err(io("the engine closed its output".to_owned()))
            }
            Self::OutputEnded {
                truncated: Some(error),
            }
            | Self::OutputInvalid(error) => Err(protocol(error)),
            Self::ReadFailed(kind) => {
                Err(io(format!("reading the engine's output failed: {kind}")))
            }
            Self::WriteFailed(kind) => Err(io(format!("writing to the engine failed: {kind}"))),
            Self::WriteStalled => Err(io("a frame write exceeded its deadline".to_owned())),
        }
    }
}

/// Whether the child exited within a wait.
enum Waited {
    Exited(ExitStatus),
    TimedOut,
    Failed,
}

/// Tokio's kill-on-drop guard stays armed after a wait error. In that case
/// the PID might no longer identify our child, so check before signalling.
struct OwnedChild(Child);

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.start_kill();
        }
    }
}

/// A running engine: the child, the queue to its stdin and the events from
/// its stdout.
///
/// Dropping it closes stdin and requests a kill for a confirmed live child.
pub(crate) struct EngineProcess {
    child: OwnedChild,
    pipes: JoinSet<()>,
    pid: u32,
    /// Whole encoded frames for the writer task. Dropping it closes stdin.
    pub(crate) frames: mpsc::Sender<Outbound>,
    /// Events and pipe failures from the reader and writer tasks.
    pub(crate) signals: mpsc::Receiver<ProcessSignal>,
    /// When the child was spawned.
    pub(crate) spawned_at: Instant,
}

impl EngineProcess {
    /// Starts the engine with piped stdin and stdout and a discarded stderr,
    /// in the host's
    /// process group and with the host's environment.
    pub(crate) fn spawn(
        config: &EngineConfig,
        relaunch_context: Option<u32>,
    ) -> Result<Self, EngineError> {
        let mut command = Command::new(&config.binary);
        command
            .args(config.arguments(relaunch_context))
            .env(STOPPED_BY_PARENT, "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // Discarded: nobody has confirmed that no engine log line carries
            // token ids, and content never reaches a log.
            .stderr(Stdio::null());
        let mut child = OwnedChild(command.spawn().map_err(|error| EngineError::Spawn {
            message: format!("{}: {error}", config.binary.display()),
        })?);
        let spawned_at = Instant::now();
        let (Some(stdin), Some(stdout)) = (child.0.stdin.take(), child.0.stdout.take()) else {
            return Err(EngineError::Spawn {
                message: "the engine's pipes were not created".to_owned(),
            });
        };
        let pid = child.0.id().unwrap_or_default();
        let (frames, queued_frames) = mpsc::channel(WRITER_QUEUE_FRAMES);
        let (signal_sender, signals) = mpsc::channel(SIGNAL_QUEUE);
        let mut pipes = JoinSet::new();
        pipes.spawn(read_events(stdout, signal_sender.clone()));
        pipes.spawn(write_frames(stdin, queued_frames, signal_sender));
        tracing::info!(pid, relaunch = relaunch_context.is_some(), "engine spawned");
        Ok(Self {
            child,
            pipes,
            pid,
            frames,
            signals,
            spawned_at,
        })
    }

    /// The child's process id.
    pub(crate) fn pid(&self) -> u32 {
        self.pid
    }

    /// Give the engine time to exit on stdin EOF.
    pub(crate) async fn shutdown(self, stop: &Stop) -> String {
        self.finish(stop, true).await
    }

    /// Stop a failed engine without the initial EOF grace period.
    pub(crate) async fn terminate(self, stop: &Stop) -> String {
        self.finish(stop, false).await
    }

    async fn finish(self, stop: &Stop, graceful: bool) -> String {
        let Self {
            mut child,
            mut pipes,
            frames,
            mut signals,
            ..
        } = self;
        drop(frames);
        let status = end_child(&mut child.0, &mut signals, stop, graceful).await;
        // No future pipe activity can affect the reaped child. Abort blocked
        // sends and join both tasks before releasing ownership.
        pipes.shutdown().await;
        describe_exit(status)
    }
}

/// Escalation cancels only a wait. Keep the same child handle until reaped.
async fn end_child(
    child: &mut Child,
    signals: &mut mpsc::Receiver<ProcessSignal>,
    stop: &Stop,
    graceful: bool,
) -> ExitStatus {
    // Child::wait and the pipe receiver are cancellation-safe. A pending
    // force takes priority even if the grace timer has already expired.
    tokio::select! {
        biased;
        () = stop.forced() => {}
        outcome = async {
            if graceful {
                let outcome = wait_exit(child, signals, STOP).await;
                if !matches!(outcome, Waited::TimedOut) {
                    return outcome;
                }
            }
            if let Some(status) = reconcile(child, stop).await {
                return Waited::Exited(status);
            }
            send_terminate(child);
            wait_exit(child, signals, STOP).await
        } => {
            if let Waited::Exited(status) = outcome {
                return status;
            }
        }
    }
    // Force can interrupt the earlier reconciliation. Require a fresh,
    // successful observation before signalling this PID in either case.
    if let Some(status) = reconcile(child, stop).await {
        return status;
    }
    if let Err(error) = child.start_kill() {
        tracing::debug!(error = %error.kind(), "SIGKILL was not delivered to the engine");
    }
    loop {
        match wait_exit(child, signals, STOP).await {
            Waited::Exited(status) => return status,
            Waited::Failed => {
                if let Some(status) = reconcile(child, stop).await {
                    return status;
                }
                // A persistently failing wait must not spin on a live child.
                sleep(STOP).await;
            }
            Waited::TimedOut => {}
        }
        tracing::warn!(
            waited_seconds = STOP.as_secs(),
            "the engine has not exited after SIGKILL"
        );
        // Let shutdown callers return at the budget, but retain ownership
        // here until the OS confirms exit. A relaunch cannot overlap it.
        stop.overdue();
    }
}

/// Some means reaped, None means confirmed still running. On a second OS
/// error retain ownership and never signal the uncertain PID or relaunch.
async fn reconcile(child: &mut Child, stop: &Stop) -> Option<ExitStatus> {
    loop {
        match child.try_wait() {
            Ok(status) => return status,
            Err(error) => {
                tracing::warn!(error = %error.kind(), "engine exit could not be confirmed");
                stop.overdue();
                sleep(STOP).await;
            }
        }
    }
}

/// Sends SIGTERM to a child that has not been reaped.
fn send_terminate(child: &Child) {
    // `id` is `None` once the child was reaped, so a recycled pid is never signalled.
    let Some(pid) = child.id().and_then(|id| i32::try_from(id).ok()) else {
        return;
    };
    if let Err(errno) = kill(Pid::from_raw(pid), UnixSignal::SIGTERM) {
        tracing::debug!(pid, error = %errno, "SIGTERM was not delivered to the engine");
    }
}

/// Waits up to `budget` for the child to exit, draining its events meanwhile
/// so that an engine writing its last frames is never blocked on a full pipe.
async fn wait_exit(
    child: &mut Child,
    signals: &mut mpsc::Receiver<ProcessSignal>,
    budget: Duration,
) -> Waited {
    let exit = async {
        loop {
            // Both branches are cancellation-safe: `Child::wait` may be
            // dropped and called again, and `recv` loses no message.
            tokio::select! {
                status = child.wait() => return status,
                Some(_) = signals.recv() => {}
            }
        }
    };
    match timeout(budget, exit).await {
        Ok(Ok(status)) => Waited::Exited(status),
        Ok(Err(error)) => {
            tracing::warn!(error = %error.kind(), "waiting for the engine failed");
            Waited::Failed
        }
        Err(_) => Waited::TimedOut,
    }
}

/// How the engine exited, for the log.
fn describe_exit(status: ExitStatus) -> String {
    match (status.code(), status.signal()) {
        (Some(code), _) => format!("exited with status {code}"),
        (None, Some(signal)) => format!("ended by signal {signal}"),
        (None, None) => "exited".to_owned(),
    }
}

/// The reader task: owns stdout and the decoder.
async fn read_events(mut stdout: ChildStdout, signals: mpsc::Sender<ProcessSignal>) {
    let mut decoder = FrameDecoder::for_engine_events();
    let mut chunk = vec![0u8; READ_CHUNK_BYTES];
    loop {
        let read = match stdout.read(&mut chunk).await {
            Ok(0) => {
                let truncated = decoder.finish().err();
                let _ = signals.send(ProcessSignal::OutputEnded { truncated }).await;
                return;
            }
            Ok(read) => read,
            Err(error) => {
                let _ = signals.send(ProcessSignal::ReadFailed(error.kind())).await;
                return;
            }
        };
        decoder.feed(&chunk[..read]);
        loop {
            match decoder.next_frame() {
                Ok(Some(frame)) => {
                    let at = Instant::now();
                    let event = match Event::decode(&frame) {
                        Ok(event) => event,
                        Err(error) => {
                            let _ = signals.send(ProcessSignal::OutputInvalid(error)).await;
                            return;
                        }
                    };
                    if signals.send(ProcessSignal::Event(event, frame, at)).await.is_err() {
                        return;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    let _ = signals.send(ProcessSignal::OutputInvalid(error)).await;
                    return;
                }
            }
        }
    }
}

/// The writer task: owns stdin and writes whole frames in the order queued.
/// It ends, closing stdin, when the queue's sender is dropped.
async fn write_frames(
    mut stdin: ChildStdin,
    mut frames: mpsc::Receiver<Outbound>,
    signals: mpsc::Sender<ProcessSignal>,
) {
    while let Some(frame) = frames.recv().await {
        let deadline = match &frame.delivery {
            Some(delivery) if delivery.stale() => continue,
            Some(delivery) => delivery.deadline,
            None => Instant::now() + WRITE_PROGRESS,
        };
        let pixels = if let Some(body) = &frame.pixels {
            let Some(rgb) = body.acquire() else {
                continue;
            };
            Some(rgb)
        } else {
            None
        };
        // Once the header starts, the complete body is owed even if the
        // route is cancelled. No other frame can interleave with these writes.
        let rgb = pixels.as_deref().map(|source| source.bytes.as_slice());
        let write = async {
            stdin.write_all(&frame.bytes).await?;
            if let Some(rgb) = rgb {
                stdin.write_all(rgb).await?;
            }
            std::io::Result::Ok(())
        };
        // A timeout may drop `write_all` after part of the frame was written.
        // That is safe only because the task then stops for good: nothing
        // more is written to this pipe and the supervisor replaces the engine.
        let failure = match timeout_at(deadline, write).await {
            Ok(Ok(())) => {
                frame.written(rgb);
                continue;
            }
            Ok(Err(error)) => ProcessSignal::WriteFailed(error.kind()),
            Err(_) => ProcessSignal::WriteStalled,
        };
        let _ = signals.send(failure).await;
        return;
    }
    // The engine takes the end of its input as a request to shut down.
    let _ = stdin.shutdown().await;
}
