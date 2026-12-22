//! The packet host supplies the independent OS record. Only privileged,
//! immutable replies bound to this exact fixture window are admissible.
use std::env;
use std::io::{ErrorKind, Read};
use std::net::Ipv4Addr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_core::{DocumentWitness, WorkerEvent};
use splash_features::fixtures::workspace_root;

use crate::p2a::fixtures::{PHASE, hash_file, hex, read};
use crate::p2a::{Fault, Result, evidence, sha256};

use super::{MISSING, Mode};

const HELPER: &str = env!("CARGO_BIN_EXE_p2a-sentinel");
const BASELINE: Fault = Fault::Blocked("unreachable PDF denial baseline");
const WAIT: Duration = Duration::from_secs(5);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Worker {
    pub pid: u32,
    pub file: Option<i32>,
    pub network: Option<i32>,
    pub before_input: bool,
    pub profile: bool,
    pub private_fds: bool,
    pub empty_env: bool,
    pub cpu_limit_s: u64,
    pub wall_limit_ns: u64,
    pub core_limit: u64,
    pub file_limit: u64,
    pub rss: u64,
    pub footprint: u64,
    pub output: u64,
    pub text_pages: Vec<u32>,
    pub raster_pages: Vec<u32>,
    pub held: bool,
    pub kill_after_ns: Option<u64>,
    pub reaped: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trace {
    pub lost: u64,
    pub baseline_pid: u32,
    pub baseline_read: bool,
    pub baseline_connect: bool,
    pub launches: u32,
    pub launch_errno: Option<i32>,
    pub worker: Option<Worker>,
    pub other_reads: u32,
    pub other_connections: u32,
    pub fallback: bool,
    pub pdfium: bool,
    pub leaked: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    arm: String,
    end: String,
    monitor: String,
    sentinel: String,
    worker: Option<String>,
    start_ns: u64,
    end_ns: u64,
    trace: Trace,
}

pub(super) struct Window {
    root: PathBuf,
    mode: Mode,
    start: u64,
    arm: String,
    inputs: Value,
    baseline: u32,
    pub witness: DocumentWitness,
    events: Receiver<WorkerEvent>,
}

fn timestamp() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

fn path(root: &Path, mode: Mode, part: &str) -> PathBuf {
    root.join(format!("media-{}-{part}.json", mode.name()))
}

fn publish(path: &Path, data: Value) -> Result<String> {
    let raw = serde_json::to_vec(&data).map_err(|_| MISSING)?;
    evidence::create(path, &raw)?;
    Ok(hex(&raw))
}

fn protected(path: &Path) -> Result<Vec<u8>> {
    let start = Instant::now();
    while !path.try_exists().map_err(|_| MISSING)? {
        if start.elapsed() >= WAIT {
            return Err(MISSING);
        }
        thread::sleep(Duration::from_millis(10));
    }
    let file = std::fs::File::open(path).map_err(|_| MISSING)?;
    let meta = file.metadata().map_err(|_| MISSING)?;
    if !meta.is_file() || meta.uid() != 0 || meta.mode() & 0o222 != 0 || meta.nlink() != 1
        || path.canonicalize().map_err(|_| MISSING)? != path
    {
        return Err(MISSING);
    }
    let mut bytes = Vec::new();
    file.take(8193).read_to_end(&mut bytes).map_err(|_| MISSING)?;
    if bytes.len() > 8192 {
        return Err(MISSING);
    }
    Ok(bytes)
}

fn inputs() -> Result<Value> {
    // Packet::open already validated the run name and binding. Re-bind the
    // case-specific inputs before executing the separate control process.
    let run = env::var("SPLASH_P2A_RUN_ID").map_err(|_| MISSING)?;
    let root = workspace_root();
    let binding = root.join("docs/discovery/evidence").join(PHASE).join(run).join("media-1.json");
    let bytes = read(&binding, 16 << 10)?;
    if hex(&bytes) != env::var("SPLASH_P2A_BINDING_SHA256").map_err(|_| MISSING)? {
        return Err(MISSING);
    }
    let inputs: Value = serde_json::from_slice(&bytes).map_err(|_| MISSING)?;
    let helper = Path::new(HELPER);
    let lock = read(&root.join("Cargo.lock"), 4 << 20)?;
    if helper.canonicalize().map_err(|_| MISSING)? != helper
        || field(&inputs, "sentinel")? != hash_file(helper)?
        || field(&inputs, "lock")? != hex(&lock)
    {
        return Err(MISSING);
    }
    let lock = std::str::from_utf8(&lock).map_err(|_| MISSING)?;
    let package = |name: &str| {
        let key = format!("name = \"{name}\"");
        let mut records = lock.split("[[package]]")
            .filter(|record| record.trim_start().lines().next() == Some(key.as_str()));
        let record = records.next().ok_or(MISSING)?;
        if records.next().is_some() { return Err(MISSING); }
        Ok(record)
    };
    let version = package("xberg-native-pdf")?;
    let worker = package("rustysplash-document-worker")?;
    if !version.lines().any(|line| line == "version = \"1.5.5\"")
        || !version.lines().any(|line| line == "checksum = \"bb365ad778a921ba71168f6b6103d069693db0dd04fe343ff206631c6f927944\"")
        || !version.lines().any(|line| line == "source = \"registry+https://github.com/rust-lang/crates.io-index\"")
        || !worker.lines().any(|line| line.trim() == "\"xberg-native-pdf\",")
        || worker.to_ascii_lowercase().contains("pdfium")
    {
        return Err(Fault::Fail("wrong PDF dependency"));
    }
    Ok(inputs)
}

fn field<'a>(inputs: &'a Value, key: &str) -> Result<&'a str> {
    inputs.get(key).and_then(Value::as_str).filter(|s| {
        s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    }).ok_or(MISSING)
}

fn baseline(witness: &DocumentWitness, port: u16) -> Result<u32> {
    let suffix = witness.sentinel().parent().and_then(Path::to_str)
        .and_then(|dir| dir.strip_prefix("/private/tmp/rustysplash-")).ok_or(BASELINE)?;
    let mut child = Command::new(HELPER).arg(suffix).arg(port.to_string())
        .env_clear().current_dir("/").stdin(Stdio::null()).stdout(Stdio::piped())
        .stderr(Stdio::null()).spawn().map_err(|_| BASELINE)?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(_)) => return Err(BASELINE),
            Ok(None) if start.elapsed() < WAIT => thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                child.wait().map_err(|_| Fault::Fail("unreaped PDF baseline"))?;
                return Err(BASELINE);
            }
        }
    }
    // The helper has exited and its entire output is one u16.
    let mut source = [0; 2];
    child.stdout.take().ok_or(BASELINE)?.read_exact(&mut source).map_err(|_| BASELINE)?;
    let (_, peer) = witness.listener().accept().map_err(|_| BASELINE)?;
    if peer.ip() != Ipv4Addr::LOCALHOST || peer.port() != u16::from_le_bytes(source) {
        return Err(BASELINE);
    }
    Ok(child.id())
}

impl Window {
    pub fn open(root: PathBuf, mode: Mode) -> Result<Self> {
        let inputs = inputs()?;
        let (sender, events) = mpsc::sync_channel(16);
        let witness = DocumentWitness::new(sender).map_err(|_| BASELINE)?;
        let addr = witness.listener().local_addr().map_err(|_| BASELINE)?;
        if addr.ip() != Ipv4Addr::LOCALHOST || addr.port() == 0 {
            return Err(BASELINE);
        }
        witness.listener().set_nonblocking(true).map_err(|_| BASELINE)?;
        let file = witness.sentinel().symlink_metadata().map_err(|_| BASELINE)?;
        let start = timestamp()?;
        let arm = publish(&path(&root, mode, "arm"), json!({
            "pid": process::id(), "dev": file.dev(), "ino": file.ino(), "port": addr.port(),
            "start_ns": start, "mode": mode.name(),
            "binding": env::var("SPLASH_P2A_BINDING_SHA256").map_err(|_| MISSING)?,
        }))?;
        let ready: Value = serde_json::from_slice(&protected(&path(&root, mode, "ready"))?)
            .map_err(|_| MISSING)?;
        if field(&ready, "arm")? != arm || field(&ready, "monitor")? != field(&inputs, "media_monitor")? {
            return Err(MISSING);
        }
        let baseline = baseline(&witness, addr.port())?;
        Ok(Self { root, mode, start, arm, inputs, baseline, witness, events })
    }

    pub fn finish(self) -> Result<(Trace, Vec<WorkerEvent>, [u8; 32])> {
        let dir = self.witness.sentinel().parent().ok_or(MISSING)?.to_owned();
        let extra = self.witness.listener().accept();
        drop(self.witness);
        if extra.is_ok() {
            return Err(Fault::Fail(super::ACCESS));
        }
        if dir.try_exists().map_err(|_| MISSING)? {
            return Err(Fault::Fail("PDF sentinel survived cleanup"));
        }
        let events: Vec<_> = self.events.try_iter().collect();
        if events.iter().any(|e| matches!(e, WorkerEvent::Attempts { file: 0, .. }
            | WorkerEvent::Attempts { network: 0, .. }))
        {
            return Err(Fault::Fail(super::ACCESS));
        }
        if !matches!(extra, Err(e) if e.kind() == ErrorKind::WouldBlock) {
            return Err(MISSING);
        }
        let stop = timestamp()?;
        let end = publish(&path(&self.root, self.mode, "end"), json!({
            "arm": self.arm, "end_ns": stop,
        }))?;
        let raw = protected(&path(&self.root, self.mode, "os"))?;
        let reply: Reply = serde_json::from_slice(&raw).map_err(|_| MISSING)?;
        if reply.arm != self.arm || reply.end != end || reply.start_ns > self.start
            || stop < self.start || reply.end_ns < stop
            || reply.monitor != field(&self.inputs, "media_monitor")?
            || reply.sentinel != field(&self.inputs, "sentinel")?
            || reply.trace.baseline_pid != self.baseline
        {
            return Err(MISSING);
        }
        match (&reply.worker, &reply.trace.worker) {
            (Some(digest), Some(_)) if digest != field(&self.inputs, "worker")? => {
                return Err(Fault::Fail("wrong PDF executable"));
            }
            (Some(_), None) | (None, Some(_)) => return Err(MISSING),
            _ => {}
        }
        Ok((reply.trace, events, sha256(&raw)))
    }
}
