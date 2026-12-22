//! Occupy a real engine slot for saturation. For deadline attribution only
//! constrain the caller runtime's blocking pool, leaving its timer, socket,
//! consumer, daemon and native engine running throughout.
use std::time::{Duration, Instant};

use futures::StreamExt;
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{ChatRequest, Error, Event, FrameType, Observation, Splash};
use tokio::runtime::Builder;
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::{sleep, timeout};

use super::{BUSY, Checks, Context, DEADLINE, Fault, Host, INPUT, RECORD, Result, flag, num};

const STALL: Fault = Fault::Blocked("missing controlled delivery or setup stall");
const LEAK: Fault = Fault::Fail("host cancellation or release outside limit");
const LIMIT: Duration = Duration::from_secs(5);

fn micros(start: Instant, end: Instant) -> Result<u64> {
    end.checked_duration_since(start).ok_or(RECORD)?.as_micros().try_into().map_err(|_| RECORD)
}

struct Counters {
    pid: u32,
    submitted: u64,
    cancelled: u64,
    timed_out: u64,
    active: u32,
}

async fn counters(host: &Host<'_>) -> Result<Counters> {
    let status = host.api.status().await.map_err(|_| RECORD)?;
    let requests = status.engine.as_ref().and_then(|engine| engine.get("requests")).ok_or(RECORD)?;
    Ok(Counters {
        pid:status.engine_pid.ok_or(RECORD)?,
        submitted:num(requests, "submitted")?,
        cancelled:num(requests, "cancelled")?,
        timed_out:num(requests, "timed_out")?,
        active:status.active_requests.ok_or(RECORD)?,
    })
}

async fn release(
    host: &Host<'_>, name: &str, start: Instant, ready: Instant, end: Instant, before: Counters,
) -> Result<Value> {
    loop {
        let request = host.request(name, start, ready)?;
        request.engine_id()?;
        let mut last = end;
        let cancelled = request.frames.iter().any(|frame| {
            if frame.kind == FrameType::Cancel {
                last = last.max(frame.at);
                true
            } else {
                false
            }
        });
        let mut released = false;
        for (at, event) in &request.core {
            if matches!(event, Observation::CapacityReleased) {
                released = true;
                last = last.max(*at);
            }
        }
        let mut input = host.live.is_none();
        let mut slot = host.live.is_none();
        for event in &request.admission {
            match event.state {
                AdmissionState::Released { total: 0, .. } => input = true,
                AdmissionState::Finished { slots: 0 } => slot = true,
                _ => continue,
            }
            last = last.max(event.at);
        }
        let after = timeout(Duration::from_secs(2).saturating_sub(end.elapsed()), counters(host))
            .await.map_err(|_| LEAK)??;
        if after.pid != before.pid || before.active != 0 {
            return Err(LEAK);
        }
        if released && slot && input && after.active == 0 {
            last = last.max(Instant::now());
            return Ok(json!({
                "release_us":micros(end, last)?, "cancelled":cancelled,
                "tokens":request.count(FrameType::Tokens),
                "submissions":after.submitted.checked_sub(before.submitted),
                "cancel_count":after.cancelled.checked_sub(before.cancelled),
                "timeout_count":after.timed_out.checked_sub(before.timed_out),
                "cancel_requested":request.core.iter().any(|(_, event)| {
                    matches!(event, Observation::CancelRequested)
                }),
                "done":request.count(FrameType::Done),
            }));
        }
        if end.elapsed() >= Duration::from_secs(2) {
            return Err(LEAK);
        }
        sleep(Duration::from_millis(5)).await;
    }
}

pub(super) async fn busy(ctx: &Context, host: &Host<'_>) -> Result<Value> {
    let wire = ctx.fixtures.json("wire.json")?;
    let reference = wire.pointer("/errors/0").ok_or(INPUT)?;
    let request = host.bind("holder", host.prompt(ctx, true)?);
    let initial = counters(host).await?;
    let started = Instant::now();
    let mut stream = host.api.chat_stream(request).await.map_err(|_| STALL)?;
    let ready = Instant::now();
    if !matches!(stream.next().await, Some(Ok(Event::Content(_)))) {
        return Err(STALL);
    }
    let before = host.observer.snapshot()?.dispatches();
    let probe = host.bind("busy", host.prompt(ctx, false)?);
    let sent = Instant::now();
    let result = timeout(Duration::from_secs(5), host.api.chat(probe)).await
        .map_err(|_| Fault::Fail(BUSY))?;
    let rejected = host.request("busy", sent, Instant::now())?;
    let delay = match result {
        Err(Error::EngineBusy { retry_after_seconds }) => Some(retry_after_seconds),
        _ => None,
    };
    let wire_delay = if let Some(service) = host.live {
        let reply = service.chat(&host.seed(ctx)?).await?;
        let snapshot = service.observer.snapshot()?;
        let raw = snapshot.request(&reply.request_id(&snapshot)?)?;
        let value = reply.json()?;
        let error = value.get("error").ok_or(Fault::Fail(BUSY))?;
        let headers = reply.headers.get_all("retry-after");
        let mut values = headers.iter();
        let seconds = values.next().and_then(|v| v.to_str().ok()).and_then(|s| s.parse::<u32>().ok());
        if values.next().is_some() || seconds.is_none_or(|n| n == 0)
            || error.get("retry_after_seconds") != Some(&json!(seconds))
            || error.get("message").and_then(Value::as_str) != Some("request queue is full")
            || error.get("code") != reference.get("code") || error.get("type") != reference.get("type")
            || u64::from(reply.status) != num(reference, "status")?
            || !raw.frames.is_empty()
        {
            return Err(Fault::Fail("wrong overload envelope or Retry-After"));
        }
        seconds
    } else {
        None
    };
    let holder = host.request("holder", started, ready)?;
    let still_active = holder.count(FrameType::Tokens) > 0 && holder.count(FrameType::Done) == 0
        && !holder.core.iter().any(|(_, event)| matches!(event, Observation::CapacityReleased));
    let dropped = Instant::now();
    drop(stream);
    let cleanup = release(host, "holder", started, ready, dropped, initial).await?;
    let observed = json!({
        "active":still_active, "typed":delay.is_some(), "delay":delay, "wire_delay":wire_delay,
        "no_dispatch":rejected.frames.is_empty() && before == host.observer.snapshot()?.dispatches(),
        "cleanup":cleanup
    });
    compare_busy(&observed, host.live.is_some(), &mut Checks::default())?;
    Ok(observed)
}

// A blocking worker announces that it has taken the only slot before
// the caller submits work. Both holds self-release even on cancellation.
async fn occupy(until: Instant) -> Result<(Instant, JoinHandle<Instant>)> {
    let (tx, rx) = oneshot::channel();
    let handle = spawn_blocking(move || {
        let _ = tx.send(Instant::now());
        std::thread::sleep(until.saturating_duration_since(Instant::now()));
        Instant::now()
    });
    Ok((rx.await.map_err(|_| STALL)?, handle))
}

struct Clock {
    start: Instant,
    setup: Instant,
    delivery: Instant,
    expiry: Instant,
    resumed: Instant,
    contention: u64,
    timeout: bool,
    ended: bool,
}

async fn timed(api: Splash, request: ChatRequest) -> Result<Clock> {
    let (held, prepare) = occupy(Instant::now() + Duration::from_millis(1250)).await?;
    let start = Instant::now();
    let setup = api.chat_stream(request).await;
    let ready = Instant::now();
    let free = prepare.await.map_err(|_| STALL)?;
    let mut stream = setup.map_err(|_| STALL)?;
    if held > start || free > ready || !matches!(stream.next().await, Some(Ok(Event::Content(_)))) {
        return Err(STALL);
    }
    let (delivery, waiter) = occupy(start + Duration::from_millis(5350)).await?;
    // Read continuously through queued deltas. The call stays pending on
    // real work in Project (Managed) or the SSE decoder (Attach).
    let mut pending = delivery;
    let mut late = false;
    let expired = loop {
        match stream.next().await {
            Some(Ok(Event::Content(_))) => {
                pending = Instant::now();
                late |= pending >= start + LIMIT;
            }
            Some(Err(Error::EngineRequest { code, .. })) => break code == "deadline_exceeded",
            _ => break false,
        }
    };
    let expiry = Instant::now();
    let ended = stream.next().await.is_none();
    let resumed = waiter.await.map_err(|_| STALL)?;
    if pending >= start + LIMIT && !late {
        return Err(STALL);
    }
    Ok(Clock {
        start, setup:ready, delivery:pending, expiry, resumed,
        contention:micros(start, free)?, timeout:expired && !late, ended,
    })
}

pub(super) async fn deadline(ctx: &Context, host: &Host<'_>) -> Result<Value> {
    let api = host.api.clone();
    let mut request = host.bind("clock", host.prompt(ctx, true)?);
    request.deadline = Some(LIMIT);
    let initial = counters(host).await?;
    let times = spawn_blocking(move || {
        let rt = Builder::new_current_thread().enable_all().max_blocking_threads(1)
            .build().map_err(|_| STALL)?;
        rt.block_on(async move {
            timeout(Duration::from_secs(8), timed(api, request)).await
                .map_err(|_| Fault::Fail(DEADLINE))?
        })
    }).await.map_err(|_| STALL)??;
    let cleanup = release(host, "clock", times.start, times.setup, times.expiry, initial).await?;
    let observed = host.request("clock", times.start, times.setup)?;
    let stalled = observed.frames.iter().any(|frame| {
        frame.kind == FrameType::Tokens && frame.at > times.delivery && frame.at < times.expiry
    });
    let snapshot = host.observer.snapshot()?;
    let caller = snapshot.request("clock")?;
    let setup = caller.core.iter().any(|(at, event)| {
        matches!(event, Observation::StreamReady) && (times.start..=times.setup).contains(at)
    });
    let proof = json!({
        "setup_us":micros(times.start, times.setup)?, "contention_us":times.contention,
        "ready":setup, "delivery_us":micros(times.start, times.delivery)?,
        "resumed_us":micros(times.start, times.resumed)?, "blocked_delivery":stalled,
        "expiry_us":micros(times.start, times.expiry)?, "timeout":times.timeout,
        "ended":times.ended, "cleanup":cleanup
    });
    compare_clock(&proof, &mut Checks::default())?;
    Ok(proof)
}

fn compare_busy(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    checks.witness(flag(row, "active"), "missing real saturation")?;
    checks.require(flag(row, "typed") && num(row, "delay")? > 0, BUSY)?;
    checks.require(flag(row, "no_dispatch") && (!attached || row.get("delay") == row.get("wire_delay")),
        "overload retry or extra dispatch")?;
    let cleanup = row.get("cleanup").ok_or(RECORD)?;
    checks.require(flag(cleanup, "cancelled") && num(cleanup, "release_us")? <= 2_000_000
        && num(cleanup, "submissions")? == 1 && num(cleanup, "cancel_count")? == 1
        && num(cleanup, "timeout_count")? == 0,
        "stalled host drop did not cancel")
}

fn compare_clock(row: &Value, checks: &mut Checks) -> Result<()> {
    let setup = num(row, "setup_us")?;
    checks.witness(flag(row, "ready") && (1_000_000..=2_000_000).contains(&setup)
        && (1_000_000..=setup).contains(&num(row, "contention_us")?), "missing real setup contention")?;
    let delivery = num(row, "delivery_us")?;
    checks.witness((setup..5_000_000).contains(&delivery)
        && num(row, "resumed_us")? > 5_000_000 && flag(row, "blocked_delivery"),
        "missing delivery stall across deadline")?;
    checks.require((4_750_000..=5_250_000).contains(&num(row, "expiry_us")?), DEADLINE)?;
    checks.require(flag(row, "timeout") && flag(row, "ended"), "host late delivery or success")?;
    let cleanup = row.get("cleanup").ok_or(RECORD)?;
    let ended = (num(cleanup, "cancel_count")?, num(cleanup, "timeout_count")?);
    checks.require(matches!(ended, (1, 0) | (0, 1)) && num(cleanup, "submissions")? == 1
        && (flag(cleanup, "cancelled") || flag(cleanup, "cancel_requested"))
        && num(cleanup, "release_us")? <= 2_000_000 && num(cleanup, "tokens")? > 0,
        "deadline cancellation and release")
}

pub(super) fn compare(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    compare_busy(row.get("pressure").ok_or(RECORD)?, attached, checks)?;
    compare_clock(row.get("clock").ok_or(RECORD)?, checks)
}
