//! Interrupt a live, identified stream. Never signal a process discovered
//! solely by executable name or by following an untrusted HTTP PID.
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use splash_core::FrameType;
use splash_features::{fixtures, procs};
use tokio::task::spawn_blocking;

use crate::p2a::coverage;
use super::super::live::{self, Live, Wire};
use super::{Checks, FAILURE, Fault, RECORD, Result, client, flag, number};

const OWNERSHIP: Fault = Fault::Blocked("cannot establish interrupted engine ownership");
const INACTIVE: Fault = Fault::Blocked("missing in-flight engine loss");
const RECOVERY: Fault = Fault::Fail("engine did not recover");

fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| RECORD)?
        .as_nanos().try_into().map_err(|_| RECORD)
}

fn owned(pid: u32) -> Result<()> {
    let table = procs::process_table().map_err(|_| OWNERSHIP)?;
    let row = table.iter().find(|entry| entry.pid == pid).ok_or(OWNERSHIP)?;
    let mut args = row.arguments.split_whitespace();
    let binary = fixtures::engine_binary();
    let model = fixtures::model_dir();
    if pid <= 1 || row.parent != std::process::id()
        || Path::new(&row.executable).file_name() != binary.file_name()
        || args.next().map(Path::new) != Some(binary.as_path())
        || args.next() != Some("serve-native")
        || args.next().map(Path::new) != Some(model.as_path())
    {
        return Err(OWNERSHIP);
    }
    Ok(())
}

async fn replacement(live: &Live<'_>) -> Result<u32> {
    if !procs::wait_until_gone(live.engine, Duration::from_secs(10)).await {
        return Err(RECOVERY);
    }
    // Poll readiness only. Never repeat the interrupted chat or the new one.
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(600) {
        if live.ready().await?.status == 200 {
            let status = live.status().await?;
            let pid = number(&status, "engine_pid").and_then(|n| u32::try_from(n).ok())
                .filter(|&pid| pid > 1 && pid != live.engine).ok_or(RECOVERY)?;
            if status.get("model_id").and_then(Value::as_str) != Some(live.model.as_str())
                || status.get("state").and_then(Value::as_str) != Some("ready")
                || status.get("mode").and_then(Value::as_str) != Some("managed")
            {
                return Err(RECOVERY);
            }
            live::observe_engine(pid).await?;
            spawn_blocking(move || owned(pid)).await.map_err(|_| OWNERSHIP)??;
            return Ok(pid);
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Err(RECOVERY)
}

pub(super) async fn interrupt(live: &Live<'_>, body: &Value) -> Result<(Wire, Value)> {
    // This turn must fail because its owner died. A request-level native
    // rejection is a competing cause, never proof of an interrupted stream.
    let route = live.observer.arm_rejection()?;
    let begin_ns = now()?;
    let mut stream = live.open(body).await?;
    let first = stream.next_event().await?.ok_or(Fault::Fail(FAILURE))?;
    let initial = first.data.as_ref().filter(|v| client::start(v)).ok_or(Fault::Fail(FAILURE))?;
    let id = initial.get("id").and_then(Value::as_str).and_then(|s| s.strip_prefix("chatcmpl-"))
        .ok_or(Fault::Fail(FAILURE))?.to_owned();
    if stream.wire.status != 200 || stream.wire.headers_at > first.at {
        return Err(Fault::Fail(FAILURE));
    }
    // Require actual generation on this admission as well as the opening
    // assistant event. An early terminal or a lost binding disarms the kill.
    let active_at = loop {
        let event = stream.next_event().await?.ok_or(INACTIVE)?;
        let data = event.data.ok_or(INACTIVE)?;
        if data.get("error").is_some() || data.pointer("/choices/0/finish_reason") != Some(&Value::Null) {
            return Err(INACTIVE);
        }
        if data.pointer("/choices/0/delta/content").and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
        {
            break event.at;
        }
    };
    let pid = live.engine;
    let observer = live.observer.clone();
    let started = stream.wire.started;
    let headers = stream.wire.headers_at;
    let sent_at = spawn_blocking(move || {
        owned(pid)?;
        let snapshot = observer.snapshot()?;
        if snapshot.request_id_between(started, headers)? != id {
            return Err(OWNERSHIP);
        }
        let request = snapshot.request(&id)?;
        request.start()?;
        if request.count(FrameType::Tokens) == 0 || request.count(FrameType::Done) != 0
            || request.count(FrameType::Error) != 0
        {
            return Err(INACTIVE);
        }
        let at = Instant::now();
        procs::kill_process(pid).map_err(|_| INACTIVE)?;
        Ok(at)
    }).await.map_err(|_| OWNERSHIP)??;
    let wire = stream.finish().await?;
    let end_ns = now();
    let snapshot = live.observer.snapshot()?;
    let id = wire.request_id(&snapshot)?;
    let request = snapshot.request(&id)?;
    let request_id = request.engine_id()?;
    let coverage = end_ns.and_then(|end| coverage::delivery(pid, request_id, begin_ns, end));
    let private = route.finish(&id);
    let error_after = wire.events()?.iter().any(|event| {
        event.at >= sent_at && event.data.as_ref().is_some_and(|v| v.get("error").is_some())
    });
    // Stop before issuing any further chat on the first unexpected result.
    let response = client::read(&wire, true, &live.model)?;
    classified(&response, &mut Checks::default())?;
    if !error_after || active_at > sent_at || wire.headers.get_all("retry-after").iter().next().is_some()
        || snapshot.request_id_between(started, wire.finished.ok_or(RECORD)?)? != id
    {
        return Err(Fault::Fail(FAILURE));
    }
    if let Some(native) = private? {
        if native.engine_pid() != pid || native.request_id() != request_id {
            return Err(Fault::Fail("worker interruption crossed requests"));
        }
        return Err(INACTIVE);
    }
    if request.count(FrameType::Done) != 0 {
        return Err(INACTIVE);
    }
    coverage?;
    let next = replacement(live).await?;
    let proof = json!({
        "original": pid, "replacement": next, "owned": true, "gone": true,
        "request_id": request_id, "isolated_loss": true,
        "after_start": first.at <= active_at && active_at <= sent_at,
        "error_after_signal": error_after, "tokens": request.count(FrameType::Tokens),
        "signal_us": sent_at.duration_since(started).as_micros() as u64,
        "ready_us": started.elapsed().as_micros() as u64
    });
    Ok((wire, proof))
}

fn classified(response: &Value, checks: &mut Checks) -> Result<()> {
    let sequence = client::kinds(response)?;
    let deltas = sequence.strip_prefix(&[client::START])
        .and_then(|rest| rest.strip_suffix(&[client::ERROR, client::DONE]));
    let error = response.get("events").and_then(Value::as_array)
        .and_then(|events| events.iter().find(|item| number(item, "kind") == Some(client::ERROR)));
    checks.require(deltas.is_some_and(|items| !items.is_empty()
        && items.iter().all(|&item| item == client::DELTA))
        && error.is_some_and(|item| flag(item, "classified"))
        && response.get("finish").is_some_and(Value::is_null)
        && response.get("usage").is_some_and(Value::is_null), FAILURE)
}

pub(super) fn compare(row: &Value, response: &Value, checks: &mut Checks) -> Result<()> {
    classified(response, checks)?;
    let proof = row.get("loss").ok_or(RECORD)?;
    checks.witness(flag(proof, "owned") && flag(proof, "after_start")
        && flag(proof, "isolated_loss") && number(proof, "original").is_some_and(|pid| pid > 1)
        && number(proof, "request_id").is_some_and(|id| id != 0)
        && number(proof, "request_id") == number(row, "engine_id")
        && flag(proof, "error_after_signal") && number(proof, "tokens").is_some_and(|n| n > 0),
        "missing live loss proof")?;
    checks.require(flag(proof, "gone") && number(proof, "original") != number(proof, "replacement")
        && number(proof, "signal_us") < number(proof, "ready_us"), "missing engine replacement")
}
