//! Baseline and actual worker effects must refer to the same owned targets.
use std::io::{ErrorKind, Read};
use std::net::Ipv4Addr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_core::{DocumentWitness, WorkerEvent};

use crate::p2a::{Fault, Result};
use super::super::monitor::{Arm, HELPER, combine};
use super::{MISSING, Mode};

const BASELINE: Fault = Fault::Blocked("unreachable PDF denial baseline");
const WAIT: Duration = Duration::from_secs(5);

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Worker {
    pub pid: u32,
    pub born_ns: u64,
    pub file_dev: u64,
    pub file_ino: u64,
    pub loopback: bool,
    pub port: u16,
    pub file: Option<i32>,
    pub network: Option<i32>,
    pub before_input: bool,
    pub profile: bool,
    pub private_fds: bool,
    pub empty_env: bool,
    pub cpu_limit_s: u64,
    pub core_limit: u64,
    pub file_limit: u64,
    pub rss: u64,
    pub footprint: u64,
    pub output: u64,
    pub input_released: bool,
    pub held: bool,
    pub kill_after_ns: Option<u64>,
    pub reaped: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Trace {
    pub lost: u64,
    pub baseline_pid: u32,
    pub baseline_born_ns: u64,
    pub baseline_reaped: bool,
    pub dev: u64,
    pub ino: u64,
    pub loopback: bool,
    pub port: u16,
    pub guard_dev: u64,
    pub guard_ino: u64,
    pub attributed: bool,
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
struct Proof {
    sentinel: String,
    worker_sha256: Value,
    effects: Trace,
}

pub(super) struct Window {
    arm: Arm,
    mode: Mode,
    baseline: u32,
    file: (u64, u64),
    port: u16,
    guard: (u64, u64),
    pub witness: DocumentWitness,
    events: Receiver<WorkerEvent>,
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
        let (sender, events) = mpsc::sync_channel(16);
        let witness = match mode {
            Mode::Pdf => DocumentWitness::new(sender),
            Mode::Expiry => DocumentWitness::new_held(sender),
            Mode::Denied => DocumentWitness::new_denied(sender),
        }.map_err(|_| BASELINE)?;
        let addr = witness.listener().local_addr().map_err(|_| BASELINE)?;
        if addr.ip() != Ipv4Addr::LOCALHOST || addr.port() == 0 {
            return Err(BASELINE);
        }
        let port = addr.port();
        witness.listener().set_nonblocking(true).map_err(|_| BASELINE)?;
        let sentinel = witness.sentinel().symlink_metadata().map_err(|_| BASELINE)?;
        let file = (sentinel.dev(), sentinel.ino());
        let guard = if mode == Mode::Denied {
            let entry = witness.sentinel().with_file_name("launch-guard")
                .symlink_metadata().map_err(|_| BASELINE)?;
            if !entry.is_file() || entry.mode() & 0o777 != 0 {
                return Err(BASELINE);
            }
            (entry.dev(), entry.ino())
        } else {
            (0, 0)
        };
        let arm = Arm::open(&root, mode.name(), json!({
            "dev":file.0, "ino":file.1, "port":port,
            "guard_dev":guard.0, "guard_ino":guard.1,
        }))?;
        let baseline = match baseline(&witness, port) {
            Ok(pid) => pid,
            Err(error) => {
                drop(witness);
                return combine(Err(error), arm.finish(Value::Null)).map(|(never, _)| never);
            }
        };
        Ok(Self { arm, mode, baseline, file, port, guard, witness, events })
    }

    pub fn finish(self, target: Value) -> Result<(Trace, Vec<WorkerEvent>, [u8; 32])> {
        let dir = self.witness.sentinel().parent().map(Path::to_owned);
        let extra = self.witness.listener().accept();
        drop(self.witness);
        let events: Vec<_> = self.events.try_iter().collect();
        let local = (|| {
            if extra.is_ok() || events.iter().any(|e| matches!(e,
                WorkerEvent::Attempts { file: 0, .. } | WorkerEvent::Attempts { network: 0, .. }))
            {
                return Err(Fault::Fail(super::ACCESS));
            }
            if self.mode == Mode::Denied && events.iter().any(|e| matches!(e, WorkerEvent::Launched { .. })) {
                return Err(Fault::Fail("blocked launch ran worker"));
            }
            if self.mode == Mode::Expiry && events.iter().any(|e| matches!(e, WorkerEvent::Released { .. })) {
                return Err(Fault::Fail("document released during expiry hold"));
            }
            if dir.ok_or(MISSING)?.try_exists().map_err(|_| MISSING)? {
                return Err(Fault::Fail("PDF sentinel survived cleanup"));
            }
            if !matches!(extra, Err(e) if e.kind() == ErrorKind::WouldBlock) {
                return Err(MISSING);
            }
            Ok(())
        })();
        let external = (|| {
            let record = self.arm.finish(target)?;
            let effects = record.trace.get("effects").ok_or(MISSING)?;
            let nullable = effects.get("worker").is_some_and(|worker| {
                worker.is_null() || ["file", "network", "kill_after_ns"].iter()
                    .all(|key| worker.get(*key).is_some())
            }) && effects.get("launch_errno").is_some();
            let proof: Proof = serde_json::from_value(record.trace).map_err(|_| MISSING)?;
            let trace = proof.effects;
            if self.mode == Mode::Denied && trace.worker.is_some() {
                return Err(Fault::Fail("blocked launch ran worker"));
            }
            super::safety(&trace, &mut crate::p2a::Checks::default())?;
            if !record.complete || !nullable || !trace.attributed
                || !self.arm.matches("sentinel", &proof.sentinel)?
                || trace.baseline_pid != self.baseline || trace.baseline_born_ns == 0
                || (trace.dev, trace.ino) != self.file || trace.port != self.port || !trace.loopback
                || (trace.guard_dev, trace.guard_ino) != self.guard
            {
                return Err(MISSING);
            }
            if let Some(worker) = &trace.worker {
                if !self.arm.matches("worker", proof.worker_sha256.as_str().ok_or(MISSING)?)? {
                    return Err(Fault::Fail("wrong PDF executable"));
                }
                if worker.born_ns <= trace.baseline_born_ns || !worker.loopback
                    || (worker.file_dev, worker.file_ino) != self.file || worker.port != self.port
                {
                    return Err(MISSING);
                }
            } else if !proof.worker_sha256.is_null() {
                return Err(MISSING);
            }
            Ok((trace, events, record.digest))
        })();
        combine(local, external).map(|(_, record)| record)
    }
}

