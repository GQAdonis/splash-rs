//! Independent native error comparisons for HOST-1 and WIRE-1. The public
//! frame observer deliberately excludes engine error text. A trusted local
//! observer supplies a short-lived equality reference for this request only.
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::Deserialize;
use serde_json::{Value, json};
use splash_core::{Error, FrameType};
use tokio::task::spawn_blocking;

use crate::p2a::{evidence, fixtures::hex, live::Live};
use super::{
    Checks, Context, Fault, Host, INPUT, RECORD, Result, SERVICE_SECONDS, flag, num, put, text,
};

const AUTHORITY: Fault = Fault::Fail("client authority override or dispatch");
const MISSING: Fault = Fault::Blocked("independent native rejection unavailable");
const CLASS: Fault = Fault::Fail("wrong native error or envelope");
const PRIVACY: Fault = Fault::Fail("engine message outside requester");

fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Native {
    read_ns: u64,
    code: String,
    message_sha256: String,
    retryable: bool,
    retry_after_seconds: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    monitor: String,
    window: String,
    runner: u32,
    engine: u32,
    request_id: u64,
    start_ns: u64,
    end_ns: u64,
    lost: u64,
    logged: u64,
    other_recipients: u64,
    errors: u64,
    native: Option<Native>,
    wire_status: Option<u16>,
    wire_error: Option<Value>,
}

fn read_reply(path: &Path) -> Result<Reply> {
    let start = Instant::now();
    while !path.try_exists().map_err(|_| MISSING)? {
        if start.elapsed() > Duration::from_secs(5) {
            return Err(MISSING);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let meta = fs::symlink_metadata(path).map_err(|_| MISSING)?;
    if !meta.is_file() || meta.uid() != 0 || meta.nlink() != 1 || meta.mode() & 0o222 != 0
        || meta.len() > 4096
    {
        return Err(MISSING);
    }
    let file = File::open(path).map_err(|_| MISSING)?;
    let opened = file.metadata().map_err(|_| MISSING)?;
    if opened.dev() != meta.dev() || opened.ino() != meta.ino() {
        return Err(MISSING);
    }
    fs::remove_file(path).map_err(|_| MISSING)?;
    let mut bytes = Vec::new();
    file.take(4097).read_to_end(&mut bytes).map_err(|_| MISSING)?;
    if bytes.len() > 4096 {
        return Err(MISSING);
    }
    serde_json::from_slice(&bytes).map_err(|_| MISSING)
}

struct Window {
    name: &'static str,
    engine: u32,
    start: u64,
    end: u64,
    id: u64,
}

impl Window {
    async fn read(self, ctx: &Context) -> Result<Reply> {
        let root = ctx.scratch.clone();
        let monitor = ctx.host_monitor.clone().ok_or(MISSING)?;
        spawn_blocking(move || {
            let runner = std::process::id();
            let window = serde_json::to_vec(&json!({
                "runner":runner, "engine":self.engine, "request_id":self.id,
                "start_ns":self.start, "end_ns":self.end, "name":self.name
            })).map_err(|_| MISSING)?;
            let stem = format!("host-{}", self.name);
            evidence::create(&root.join(format!("{stem}-window.json")), &window)?;
            let reply = read_reply(&root.join(format!("{stem}-os.json")))?;
            if reply.monitor != monitor || reply.window != hex(&window)
                || reply.runner != runner || reply.engine != self.engine
                || reply.request_id != self.id || reply.start_ns > self.start
                || reply.end_ns < self.end
            {
                return Err(MISSING);
            }
            if reply.logged != 0 || reply.other_recipients != 0 {
                return Err(PRIVACY);
            }
            if reply.errors > 1 {
                return Err(CLASS);
            }
            let native = reply.native.as_ref().ok_or(MISSING)?;
            if reply.lost != 0 || reply.errors != 1 || !(self.start..=self.end).contains(&native.read_ns)
                || native.message_sha256.len() != 64
                || !native.message_sha256.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            {
                return Err(MISSING);
            }
            Ok(reply)
        }).await.map_err(|_| MISSING)?
    }
}

fn envelope(reference: &Value, native: &Native, error: &Value) -> bool {
    error.get("code") == reference.get("code")
        && error.get("type") == reference.get("type")
        && error.get("engine_code").and_then(Value::as_str) == Some(native.code.as_str())
        && error.get("retryable").and_then(Value::as_bool) == Some(native.retryable)
        && match error.get("retry_after_seconds") {
            Some(value) => value.as_u64() == Some(u64::from(native.retry_after_seconds)),
            None => !native.retryable,
        }
}

fn deadline_reference(ctx: &Context) -> Result<Value> {
    let wire = ctx.fixtures.json("wire.json")?;
    wire.pointer("/errors/1").cloned().ok_or(INPUT)
}

pub(super) async fn native(ctx: &Context, host: &Host<'_>, engine: u32) -> Result<Value> {
    let attached = host.live.is_some();
    let name = if attached { "attached" } else { "managed" };
    let reference = deadline_reference(ctx)?;
    let mut request = host.bind(name, host.prompt(ctx, true)?);
    // Attach the local consumer for longer than the server budget. A client
    // expiry or an uncorrelated server timeout cannot satisfy this row.
    request.deadline = Some(Duration::from_secs(if attached {
        u64::from(SERVICE_SECONDS) + 10
    } else {
        3
    }));
    let start = now()?;
    let begin = Instant::now();
    let result = host.api.chat(request).await;
    let end = now()?;
    let observed = host.request(name, begin, Instant::now())?;
    let id = observed.engine_id()?;
    let reply = Window { name, engine, start, end, id }.read(ctx).await?;
    let private = reply.native.as_ref().ok_or(MISSING)?;
    if private.code != text(&reference, "/engine_code")? {
        return Err(CLASS);
    }
    let Err(Error::EngineRequest { code, message, retryable, retry_after_seconds }) = result else {
        return Err(CLASS);
    };
    let message_equal = !message.is_empty() && hex(message.as_bytes()) == private.message_sha256;
    let wire_equal = if attached {
        let error = reply.wire_error.as_ref().ok_or(CLASS)?;
        reply.wire_status == Some(200) && envelope(&reference, private, error)
            && error.get("message_sha256").and_then(Value::as_str) == Some(private.message_sha256.as_str())
    } else {
        reply.wire_error.is_none() && reply.wire_status.is_none()
    };
    Ok(json!({
        "request_id":id, "errors":reply.errors, "lost":reply.lost,
        "logged":reply.logged, "other_recipients":reply.other_recipients,
        "wire":wire_equal, "message":message_equal, "code":code == private.code,
        "retryable":retryable, "delay":retry_after_seconds,
        "retry_equal":retryable == private.retryable
            && (!retryable || retry_after_seconds == private.retry_after_seconds),
        "no_success":observed.count(FrameType::Done) == 0
    }))
}

pub(super) async fn edge(ctx: &Context, host: &Host<'_>, live: &Live<'_>) -> Result<Value> {
    let seed = host.seed(ctx)?;
    let before = live.observer.snapshot()?.dispatches();
    let mut refusals = Vec::new();
    for (field, value) in [("cache_salt", json!("client")), ("priority", json!("foreground"))] {
        let mut body = seed.clone();
        put(&mut body, field, value)?;
        let wire = live.chat(&body).await?;
        let snapshot = live.observer.snapshot()?;
        let request = snapshot.request(&wire.request_id(&snapshot)?)?;
        let value = wire.json()?;
        if wire.status != 400 || text(&value, "/error/code")? != "unsupported_field"
            || text(&value, "/error/type")? != "invalid_request_error"
            || text(&value, "/error/param")? != field || !request.frames.is_empty()
            || snapshot.dispatches() != before
        {
            return Err(AUTHORITY);
        }
        refusals.push(wire.status);
    }
    // A completed HTTP response has its own status. The in-stream error
    // observed on Attach above travels after the HTTP 200 has been sent.
    let reference = deadline_reference(ctx)?;
    let mut body = seed;
    put(&mut body, "ignore_eos", json!(true))?;
    put(&mut body, "timeout", json!(3))?;
    let start = now()?;
    let begin = Instant::now();
    let result = live.chat(&body).await;
    let end = now()?;
    let snapshot = live.observer.snapshot()?;
    let id = snapshot.request(snapshot.request_id_between(begin, Instant::now())?)?.engine_id()?;
    let reply = Window { name:"http", engine:live.engine, start, end, id }.read(ctx).await?;
    let private = reply.native.as_ref().ok_or(MISSING)?;
    let wire = result.map_err(|_| CLASS)?;
    let answer = wire.json()?;
    let error = answer.get("error").ok_or(CLASS)?;
    let message = error.get("message").and_then(Value::as_str).ok_or(CLASS)?;
    let equal = envelope(&reference, private, error) && private.code == text(&reference, "/engine_code")?
        && !message.is_empty() && hex(message.as_bytes()) == private.message_sha256
        && u64::from(wire.status) == num(&reference, "status")?;
    if !equal {
        return Err(CLASS);
    }
    Ok(json!({"refusals":refusals, "deadline":wire.status, "native":equal, "id":id}))
}

pub(super) fn compare(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    let native = row.get("native").ok_or(RECORD)?;
    checks.witness(num(native, "errors")? == 1 && num(native, "lost")? == 0
        && num(native, "request_id")? != 0, "missing native requester proof")?;
    checks.require(num(native, "logged")? == 0 && num(native, "other_recipients")? == 0,
        "engine message outside requester")?;
    checks.require(["wire", "message", "code", "retry_equal", "no_success"].iter()
        .all(|key| flag(native, key)), "lost typed native error or private message")?;
    if attached {
        let edge = row.get("edge").ok_or(RECORD)?;
        checks.require(edge.get("refusals") == Some(&json!([400,400])),
            "client authority override or dispatch")?;
        checks.require(num(edge, "deadline")? == 504 && flag(edge, "native"),
            "wrong native HTTP rejection")?;
    }
    Ok(())
}
