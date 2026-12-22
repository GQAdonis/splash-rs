//! Blocking PDF preparation. Create one budget per request and share it
//! across every file part. The parser only runs in the disposable worker.

use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::time::{Duration, Instant};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::{DocumentPage, MediaEvent};

pub(crate) mod supervisor;
pub mod wire;

/// Content-free categories for the host's error mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DocumentError {
    /// Unsupported, malformed or undecodable input.
    #[error("invalid PDF document")]
    Invalid,
    /// Request, document or worker resource limit.
    #[error("PDF processing exceeded a resource limit")]
    Limit,
    /// No trusted worker, measurement or valid reply. Never retry in process.
    #[error("document worker unavailable")]
    Unavailable,
    /// The request deadline expired.
    #[error("request timed out")]
    Timeout,
    /// The caller cancelled preparation.
    #[error("document preparation cancelled")]
    Cancelled,
}

impl From<io::Error> for DocumentError {
    fn from(_: io::Error) -> Self {
        Self::Unavailable
    }
}

/// Process and syscall observations only. Independent OS observation is
/// still required to establish confinement.
#[derive(Debug, Clone, Copy)]
pub enum WorkerEvent {
    /// The kernel refused the sandbox spawn with this error number.
    LaunchError { errno: i32 },
    /// The kernel assigned a PID to the sandbox launcher.
    Launched { pid: u32 },
    /// Results of the ordered read and connect. Zero indicates access,
    /// positive values are OS error numbers and negative values are unknown.
    Attempts { pid: u32, file: i32, network: i32 },
    /// Both explicit denials were checked before releasing the first byte.
    Released { pid: u32 },
    /// Wait confirmed SIGSTOP after the handshake and before input release.
    Held { pid: u32 },
    /// The supervisor took its wall-limit branch at this elapsed time.
    Expired { pid: u32, elapsed: Duration, limit: Duration },
    /// The supervisor is terminating the worker.
    Terminating { pid: u32 },
    /// Wait observed exit. The peak is the largest sampled byte count.
    Reaped { pid: u32, peak: u64 },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intervention {
    Observe,
    Hold,
    Deny,
}

struct Fixture {
    root: PathBuf,
    sentinel: PathBuf,
    listener: TcpListener,
    events: SyncSender<WorkerEvent>,
    intervention: Intervention,
    claimed: AtomicBool,
    launch_guard: Option<PathBuf>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(path) = &self.launch_guard {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_file(&self.sentinel);
        let _ = std::fs::remove_dir(&self.root);
    }
}

/// Private host-only fixture. Every instance owns a new directory and
/// listener. No address or path can be supplied by a request. Drop all
/// copies after the observed run to release the fixture.
#[derive(Clone)]
pub struct Witness(Arc<Fixture>);

impl Witness {
    /// Provision a baseline target pair. Reserve room for the full lifecycle
    /// in the observation channel. Missing observations fail closed.
    pub fn new(events: SyncSender<WorkerEvent>) -> io::Result<Self> {
        Self::provision(events, Intervention::Observe)
    }

    /// Bind only to one disposable invocation through its trusted observer.
    /// Stop its first worker after the handshake until normal supervision
    /// terminates it. Cloning the fixture cannot rearm the intervention.
    pub fn new_held(events: SyncSender<WorkerEvent>) -> io::Result<Self> {
        Self::provision(events, Intervention::Hold)
    }

    /// Require a real permission check during one sandbox spawn. Use only
    /// from an unprivileged host bound to the chosen disposable invocation.
    pub fn new_denied(events: SyncSender<WorkerEvent>) -> io::Result<Self> {
        Self::provision(events, Intervention::Deny)
    }

    fn provision(events: SyncSender<WorkerEvent>, intervention: Intervention) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let root = nix::unistd::mkdtemp(format!("{}XXXXXX", wire::SCRATCH).as_str())?;
        let mut fixture = Fixture {
            sentinel: root.join("denied-sentinel.txt"),
            root,
            listener,
            events,
            intervention,
            claimed: AtomicBool::new(false),
            launch_guard: None,
        };
        std::fs::write(&fixture.sentinel, b"MEDIA-1")?;
        if intervention == Intervention::Deny {
            let guard = fixture.root.join("launch-guard");
            let denied = std::fs::File::options().create_new(true).write(true).mode(0).open(&guard)?;
            drop(denied);
            fixture.launch_guard = Some(guard);
        }
        Ok(Self(Arc::new(fixture)))
    }

    fn claim(&self) -> bool {
        self.0.intervention == Intervention::Observe
            || !self.0.claimed.swap(true, Ordering::AcqRel)
    }

    /// Read from an independent baseline process before enabling observation.
    pub fn sentinel(&self) -> &Path {
        &self.0.sentinel
    }

    /// Accept the independent baseline connection before running a document.
    pub fn listener(&self) -> &TcpListener {
        &self.0.listener
    }

    fn suffix(&self) -> io::Result<&str> {
        self.0.root.to_str()
            .and_then(|path| path.strip_prefix(wire::SCRATCH))
            .filter(|name| name.len() == 6 && name.bytes().all(|c| c.is_ascii_alphanumeric()))
            .ok_or(io::ErrorKind::InvalidData.into())
    }

    fn send(&self, event: WorkerEvent) -> Result<(), DocumentError> {
        self.0.events.try_send(event).map_err(|_| DocumentError::Unavailable)
    }
}

/// Per-request budget for decoded sources and prepared pages.
pub struct Documents {
    bytes: usize,
    pages: usize,
    witness: Option<Witness>,
}

impl Default for Documents {
    fn default() -> Self {
        Self { bytes: wire::MAX_PDF_BYTES, pages: wire::MAX_PAGES, witness: None }
    }
}

impl Documents {
    /// Use the operator's isolated fixture under the identical worker profile.
    pub fn observed(witness: Witness) -> Self {
        Self { witness: Some(witness), ..Self::default() }
    }

    /// Prepare one inline PDF on the host's blocking preparation worker.
    /// The caller must discard the whole request on any error.
    pub fn extract(
        &mut self,
        encoded: &str,
        deadline: Option<Instant>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DocumentPage>, DocumentError> {
        self.extract_observed(encoded, deadline, cancelled, &|_| {})
    }

    /// Report only numeric stage evidence to the calling preparation job.
    /// Document observation does not require enabling a confinement fixture.
    pub fn extract_observed(
        &mut self,
        encoded: &str,
        deadline: Option<Instant>,
        cancelled: &dyn Fn() -> bool,
        observe: &dyn Fn(MediaEvent),
    ) -> Result<Vec<DocumentPage>, DocumentError> {
        let request = Request { deadline, cancelled };
        request.check()?;
        if self.pages == 0 || self.bytes == 0 {
            return Err(DocumentError::Limit);
        }
        let pdf = decode(encoded, self.bytes, &request).inspect_err(|error| {
            if *error == DocumentError::Invalid {
                observe(MediaEvent::InvalidPdfEncoding);
            }
        })?;
        self.bytes = self.bytes.checked_sub(pdf.len()).ok_or(DocumentError::Limit)?;
        if self.bytes == 0 {
            return Err(DocumentError::Limit);
        }
        let limits = wire::Limits {
            pages: self.pages,
            characters: wire::MAX_CHARACTERS,
            rendered: self.bytes.min(wire::MAX_RENDERED_BYTES),
        };
        let witness = self.witness.as_ref().filter(|target| target.claim());
        let (pid, raw) = supervisor::run(&request, &pdf, &limits, witness)?;
        drop(pdf);
        let pages = wire::pages(&raw, &limits, pid, observe)?;
        drop(raw);
        self.pages = self.pages.checked_sub(pages.len()).ok_or(DocumentError::Limit)?;
        let mut output = Vec::with_capacity(pages.len());
        for page in pages {
            request.check()?;
            self.bytes = self.bytes.checked_sub(page.rendered_bytes()).ok_or(DocumentError::Limit)?;
            let mut image_url = String::from(wire::PNG_PREFIX);
            STANDARD.encode_string(page.png, &mut image_url);
            output.push(DocumentPage { text: page.text, image_url });
        }
        request.check()?;
        Ok(output)
    }
}

struct Request<'a> {
    deadline: Option<Instant>,
    cancelled: &'a dyn Fn() -> bool,
}

impl Request<'_> {
    fn check(&self) -> Result<(), DocumentError> {
        if self.deadline.is_some_and(|end| Instant::now() >= end) {
            Err(DocumentError::Timeout)
        } else if (self.cancelled)() {
            Err(DocumentError::Cancelled)
        } else {
            Ok(())
        }
    }
}

fn decode(encoded: &str, remaining: usize, request: &Request<'_>) -> Result<Vec<u8>, DocumentError> {
    let data = encoded.strip_prefix("data:application/pdf;base64,").unwrap_or(encoded);
    let characters = 4 * wire::MAX_PDF_BYTES.div_ceil(3);
    if data.len() > characters + 2 * characters.div_ceil(76) {
        return Err(DocumentError::Limit);
    }
    // Keep only a bounded chunk of normalized data. A full source can
    // otherwise require another 85 MiB before any bytes reach the worker.
    const CHUNK: usize = 64 * 1024;
    let mut normalized = Vec::with_capacity(CHUNK);
    let mut pdf = Vec::with_capacity(remaining.min(data.len().div_ceil(4) * 3));
    for chunk in data.as_bytes().chunks(CHUNK) {
        request.check()?;
        for &byte in chunk {
            normalized.push(match byte {
                b' ' | b'\t' | b'\r' | b'\n' => continue,
                b'-' => b'+',
                b'_' => b'/',
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'+' | b'/' | b'=' => byte,
                _ => return Err(DocumentError::Invalid),
            });
            if normalized.len() == CHUNK {
                // Retain the final quartet so padding is legal only at EOF.
                let body = normalized.get(..CHUNK - 4).ok_or(DocumentError::Invalid)?;
                if body.contains(&b'=') {
                    return Err(DocumentError::Invalid);
                }
                if pdf.len() + body.len() / 4 * 3 > remaining {
                    return Err(DocumentError::Limit);
                }
                STANDARD.decode_vec(body, &mut pdf).map_err(|_| DocumentError::Invalid)?;
                normalized.drain(..CHUNK - 4);
            }
        }
    }
    if normalized.is_empty() {
        return Err(DocumentError::Invalid);
    }
    normalized.resize(normalized.len().next_multiple_of(4), b'=');
    let padding = normalized.iter().rev().take(2).take_while(|&&b| b == b'=').count();
    if pdf.len() + normalized.len() / 4 * 3 - padding > remaining {
        return Err(DocumentError::Limit);
    }
    STANDARD.decode_vec(normalized, &mut pdf).map_err(|_| DocumentError::Invalid)?;
    Ok(pdf)
}
