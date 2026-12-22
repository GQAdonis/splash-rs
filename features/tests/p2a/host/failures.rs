//! Compare a single native read with the same requester's delivery. Only
//! identifiers, intervals, retry metadata and comparison results survive.
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use splash_core::{Error, FrameType, NativeRejection, Observation};

use crate::p2a::{coverage, live::Live, observe::PrivateRoute};
use super::transport::{self, CLASS, Witness};
use super::{
    Checks, Context, Fault, Host, INPUT, RECORD, Result, SERVICE_SECONDS, flag, num, put, text,
};

const AUTHORITY: Fault = Fault::Fail("client authority override or dispatch");
const MISSING: Fault = Fault::Blocked("independent native rejection unavailable");

fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

struct Window {
    route: Arc<PrivateRoute>,
    engine: u32,
    start_ns: u64,
    begin: Instant,
}

struct Native {
    frame: NativeRejection,
    engine: u32,
    id: u64,
    begin: Instant,
    end: Instant,
    coverage: Result<()>,
}

impl Window {
    fn arm(host: &Host<'_>, engine: u32) -> Result<Self> {
        Ok(Self {
            route: host.observer.arm_rejection()?, engine, start_ns: now()?, begin: Instant::now(),
        })
    }

    fn finish(self, host: &Host<'_>, caller: Option<&str>) -> Result<Native> {
        let end = Instant::now();
        let end_ns = now();
        let snapshot = host.observer.snapshot()?;
        let owner = if host.live.is_some() {
            snapshot.request_id_between(self.begin, end)?
        } else {
            "managed"
        };
        let observed = snapshot.request(owner)?;
        let id = observed.engine_id()?;
        let mut coverage = end_ns.and_then(|end_ns| {
            coverage::delivery(self.engine, id, self.start_ns, end_ns)
        });
        if let Some(name) = caller {
            let mut starts = snapshot.request(name)?.core.iter().filter_map(|(at, event)| {
                if let Observation::Started { mode, .. } = event {
                    Some((at, mode))
                } else {
                    None
                }
            });
            if let Some((at, mode)) = starts.next() {
                if *mode != host.api.mode() || !(self.begin..=end).contains(at) || starts.next().is_some() {
                    return Err(CLASS);
                }
            } else {
                coverage = Err(MISSING);
            }
        }
        let frame = self.route.finish(owner)?.ok_or(MISSING)?;
        if frame.engine_pid() != self.engine || frame.request_id() != id
            || observed.count(FrameType::Done) != 0
        {
            return Err(CLASS);
        }
        // A read after client expiry cannot witness delivery, even if it
        // arrived before we drained the observer.
        if !(self.begin..=end).contains(&frame.read_at()) {
            return Err(MISSING);
        }
        Ok(Native { frame, engine: self.engine, id, begin: self.begin, end, coverage })
    }
}

impl Native {
    fn compare(
        self, delivered: Instant, code: &str, message: &str, retryable: bool, delay: u32,
    ) -> Result<Value> {
        let read = self.frame.read_at();
        let matched = self.frame.matches(self.engine, self.id, code, message, retryable, delay);
        if !matched || message.is_empty() || !retryable && delay != 0
            || !(read..=self.end).contains(&delivered)
        {
            return Err(CLASS);
        }
        self.coverage?;
        Ok(json!({
            "engine":self.engine, "request_id":self.id, "matched":matched,
            "retryable":retryable, "delay":delay,
            "read_us":read.duration_since(self.begin).as_micros() as u64,
            "delivery_us":delivered.duration_since(self.begin).as_micros() as u64,
            "end_us":self.end.duration_since(self.begin).as_micros() as u64
        }))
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
    let witness = attached.then(|| Arc::new(Witness::default()));
    if let Some(capture) = &witness {
        request = request.with_attach_witness(capture.clone());
    }
    request.deadline = Some(Duration::from_secs(if attached {
        u64::from(SERVICE_SECONDS) + 10
    } else {
        3
    }));
    let window = Window::arm(host, engine)?;
    let result = host.api.chat(request).await;
    let native = window.finish(host, Some(name))?;
    let Err(Error::EngineRequest { code, message, retryable, retry_after_seconds }) = result else {
        return Err(CLASS);
    };
    if code != text(&reference, "/engine_code")? {
        return Err(CLASS);
    }
    // Compare the typed result even if the client's transport observer was
    // lost. A proven mismatch must take precedence over missing evidence.
    let transport = witness.map(|capture| capture.deadline(native.begin, native.end, &reference));
    let delivered = match &transport {
        Some(Ok((at, body))) => {
            if body.message.as_bytes() != message.as_bytes() || body.engine_code != code
                || body.retryable != retryable
                || body.retry_after_seconds != retryable.then_some(retry_after_seconds)
            {
                return Err(CLASS);
            }
            *at
        }
        _ => native.end,
    };
    let proof = native.compare(delivered, &code, &message, retryable, retry_after_seconds);
    if let Some(Err(Fault::Fail(reason))) = &transport {
        return Err(Fault::Fail(reason));
    }
    let mut row = proof?;
    put(&mut row, "streamed", json!(transport.transpose()?.is_some()))?;
    Ok(row)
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
    let reference = deadline_reference(ctx)?;
    let mut body = seed;
    put(&mut body, "ignore_eos", json!(true))?;
    put(&mut body, "timeout", json!(3))?;
    let window = Window::arm(host, live.engine)?;
    let result = live.chat(&body).await;
    let native = window.finish(host, None)?;
    let wire = result?;
    let error = transport::http_deadline(&wire, &reference)?;
    let proof = native.compare(
        wire.finished.ok_or(MISSING)?, &error.engine_code, &error.message,
        error.retryable, error.retry_after_seconds.unwrap_or_default(),
    )?;
    Ok(json!({"refusals":refusals, "deadline":wire.status, "native":proof}))
}

fn compare_native(row: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(flag(row, "matched"), "lost typed native error or private message")?;
    checks.witness(num(row, "engine")? > 1 && num(row, "request_id")? != 0
        && num(row, "read_us")? <= num(row, "delivery_us")?
        && num(row, "delivery_us")? <= num(row, "end_us")?,
        "missing native requester proof")
}

pub(super) fn compare(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    let native = row.get("native").ok_or(RECORD)?;
    compare_native(native, checks)?;
    checks.require(native.get("streamed") == Some(&json!(attached)), "wrong requester transport")?;
    if attached {
        let edge = row.get("edge").ok_or(RECORD)?;
        let direct = edge.get("native").ok_or(RECORD)?;
        compare_native(direct, checks)?;
        checks.require(edge.get("refusals") == Some(&json!([400,400])),
            "client authority override or dispatch")?;
        checks.require(num(edge, "deadline")? == 504
            && num(direct, "engine")? == num(native, "engine")?
            && num(direct, "request_id")? != num(native, "request_id")?
            && direct.get("retryable") == native.get("retryable")
            && num(direct, "delay")? == num(native, "delay")?,
            "wrong native HTTP rejection")?;
    }
    Ok(())
}
