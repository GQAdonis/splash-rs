//! A field rejection alone cannot prove that the server never tried DNS.
//! An independent host monitor covers this runner and its descendants.
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};

use super::super::super::{evidence, fixtures};
use super::{Context, Fault, Result};

const MISSING: Fault = Fault::Blocked("missing schema network coverage");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    pid: u32,
    start_ns: u64,
    end_ns: u64,
    attempts: u64,
    lost: u64,
}

pub(super) fn now() -> Result<u64> {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?;
    elapsed.as_nanos().try_into().map_err(|_| MISSING)
}

pub(super) async fn monitor(ctx: &Context, start_ns: u64) -> Result<Value> {
    let end_ns = now()?;
    let dir = ctx.scratch.clone();
    tokio::task::spawn_blocking(move || report(&dir, start_ns, end_ns))
        .await.map_err(|_| MISSING)?
}

fn report(dir: &Path, start_ns: u64, end_ns: u64) -> Result<Value> {
    let pid = std::process::id();
    let window = json!({"pid":pid, "start_ns":start_ns, "end_ns":end_ns});
    let bytes = serde_json::to_vec(&window).map_err(|_| MISSING)?;
    let partial = dir.join("schema-window.partial");
    evidence::create(&partial, &bytes)?;
    std::fs::hard_link(partial, dir.join("schema-window.json")).map_err(|_| MISSING)?;
    let path = dir.join("schema-egress.json");
    let until = Instant::now() + Duration::from_secs(5);
    while !path.try_exists().map_err(|_| MISSING)? {
        if Instant::now() >= until {
            return Err(MISSING);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let meta = path.symlink_metadata().map_err(|_| MISSING)?;
    if !meta.is_file() || !meta.permissions().readonly() {
        return Err(MISSING);
    }
    let data = fixtures::read(&path, 4096)?;
    let proof: Report = serde_json::from_slice(&data).map_err(|_| MISSING)?;
    if proof.pid != pid || start_ns >= end_ns || proof.start_ns > start_ns
        || proof.end_ns < end_ns || proof.end_ns > now()?
    {
        return Err(MISSING);
    }
    if proof.attempts != 0 {
        return Err(Fault::Fail("external schema fetch attempted"));
    }
    Ok(json!({
        "window":window, "start_ns":proof.start_ns, "end_ns":proof.end_ns,
        "attempts":proof.attempts, "lost":proof.lost,
    }))
}
