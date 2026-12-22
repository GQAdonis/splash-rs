//! Privileged observation windows. Bind every immutable response to one
//! authenticated run and one invocation. Publish end even after a failed POST.
use std::env;
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};
use splash_features::fixtures::workspace_root;

use crate::p2a::fixtures::{PHASE, hash_file, hex, read};
use crate::p2a::{Fault, Result, evidence, sha256};

pub(super) const HELPER: &str = env!("CARGO_BIN_EXE_p2a-sentinel");
const MISSING: Fault = Fault::Blocked("missing independent media coverage");
const WAIT: Duration = Duration::from_secs(5);

fn timestamp() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

fn publish(path: &Path, data: Value) -> Result<String> {
    let raw = serde_json::to_vec(&data).map_err(|_| MISSING)?;
    let partial = path.with_extension("partial");
    evidence::create(&partial, &raw)?;
    std::fs::hard_link(&partial, path).map_err(|_| MISSING)?;
    std::fs::remove_file(partial).map_err(|_| MISSING)?;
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
    let entry = path.symlink_metadata().map_err(|_| MISSING)?;
    if !entry.is_file() || entry.uid() != 0 || entry.mode() & 0o222 != 0 {
        return Err(MISSING);
    }
    let file = std::fs::File::open(path).map_err(|_| MISSING)?;
    let meta = file.metadata().map_err(|_| MISSING)?;
    if !meta.is_file() || meta.uid() != 0 || meta.mode() & 0o222 != 0 || meta.nlink() != 1
        || entry.dev() != meta.dev() || entry.ino() != meta.ino()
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
    // case-specific inputs before enabling the observed action.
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ready {
    arm: String,
    monitor: String,
    pid: u32,
    born_ns: u64,
    start_ns: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    arm: String,
    end: String,
    monitor: String,
    pid: u32,
    born_ns: u64,
    start_ns: u64,
    end_ns: u64,
    complete: bool,
    disarmed: bool,
    trace: Value,
}

pub(super) struct Arm {
    base: PathBuf,
    arm: String,
    start: u64,
    inputs: Value,
    ready: Ready,
}

pub(super) struct Receipt {
    pub trace: Value,
    pub digest: [u8; 32],
    pub complete: bool,
}

impl Arm {
    pub(super) fn open(root: &Path, mode: &str, targets: Value) -> Result<Self> {
        let inputs = inputs()?;
        let monitor = field(&inputs, "media_monitor")?;
        let base = root.join(format!("media-{mode}"));
        let path = |part: &str| root.join(format!("media-{mode}-{part}.json"));
        let start = timestamp()?;
        let arm = publish(&path("arm"), json!({
            "pid":process::id(), "mode":mode, "start_ns":start, "targets":targets,
            "binding":env::var("SPLASH_P2A_BINDING_SHA256").map_err(|_| MISSING)?,
        }))?;
        let ready = (|| {
            let ready: Ready = serde_json::from_slice(&protected(&path("ready"))?)
                .map_err(|_| MISSING)?;
            if ready.arm != arm || ready.monitor != monitor || ready.pid != process::id()
                || ready.born_ns == 0 || ready.born_ns > ready.start_ns || ready.start_ns > start
            {
                return Err(MISSING);
            }
            Ok(ready)
        })();
        let Ok(ready) = ready else {
            publish(&path("end"), json!({"arm":arm, "end_ns":timestamp()?, "request":null}))?;
            return Err(MISSING);
        };
        Ok(Self { base, arm, start, inputs, ready })
    }

    pub(super) fn matches(&self, key: &str, digest: &str) -> Result<bool> {
        Ok(field(&self.inputs, key)? == digest)
    }

    pub(super) fn finish(&self, request: Value) -> Result<Receipt> {
        let stop = timestamp()?;
        let path = |part: &str| {
            let mut name = self.base.as_os_str().to_os_string();
            name.push(format!("-{part}.json"));
            PathBuf::from(name)
        };
        let end = publish(&path("end"), json!({"arm":self.arm, "end_ns":stop, "request":request}))?;
        let raw = protected(&path("os"))?;
        let report: Report = serde_json::from_slice(&raw).map_err(|_| MISSING)?;
        if report.arm != self.arm || report.end != end || report.monitor != self.ready.monitor
            || report.pid != self.ready.pid || report.born_ns != self.ready.born_ns
            || report.start_ns != self.ready.start_ns || stop <= self.start
            || report.end_ns < stop || report.end_ns > timestamp()?
        {
            return Err(MISSING);
        }
        Ok(Receipt {
            trace: report.trace, digest: sha256(&raw),
            complete: report.complete && report.disarmed && !request.is_null(),
        })
    }
}

// Preserve a proven breach when another source of evidence is unavailable.
pub(super) fn combine<A, B>(first: Result<A>, second: Result<B>) -> Result<(A, B)> {
    match (first, second) {
        (Err(error @ Fault::Fail(_)), _) | (_, Err(error @ Fault::Fail(_))) => Err(error),
        (Ok(a), Ok(b)) => Ok((a, b)),
        (Err(error), _) | (_, Err(error)) => Err(error),
    }
}

