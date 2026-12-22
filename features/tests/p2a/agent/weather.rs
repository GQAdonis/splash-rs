//! AGENT-1. Exercise the same binary as the UAR catalog, once per refusal.
//! A successful answer alone cannot stand in for an observed tool execution.
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, Command};
use tokio::time::timeout;

use super::super::fixtures;
use super::{Fault, Result, Value};

const IO: Fault = Fault::Blocked("weather stdio unavailable");
const FIXTURE: Fault = Fault::Blocked("weather reference unavailable");
const PROTOCOL: Fault = Fault::Fail("weather MCP protocol");

async fn ledger(path: &Path) -> Result<Vec<u8>> {
    let path = path.to_owned();
    tokio::task::spawn_blocking(move || fixtures::read(&path, 1024))
        .await
        .map_err(|_| IO)?
}

pub(super) async fn receipts(job_dir: &Path) -> Result<Value> {
    let data = ledger(&job_dir.join("weather.ledger")).await?;
    // Each entry is the prior state, outcome and resulting state. Require
    // exactly one place issuance followed by use of that very ID. A second
    // session, a refusal or a duplicate cannot complete this sequence.
    Ok(json!({
        "place": data.iter().filter(|&&b| b == b'P').count(),
        "weather": data.iter().filter(|&&b| b == b'W').count(),
        "bound": data == b"0P11W2"
    }))
}

async fn exchange(child: &mut Child, script: &[Value]) -> Result<Vec<u8>> {
    let mut input = child.stdin.take().ok_or(IO)?;
    let output = child.stdout.take().ok_or(IO)?;
    for request in script {
        let mut line = serde_json::to_vec(request).map_err(|_| FIXTURE)?;
        line.push(b'\n');
        input.write_all(&line).await.map_err(|_| IO)?;
    }
    drop(input);
    let mut bytes = Vec::new();
    output.take(8193).read_to_end(&mut bytes).await.map_err(|_| IO)?;
    if bytes.len() > 8192 || !bytes.ends_with(b"\n") {
        return Err(PROTOCOL);
    }
    if !child.wait().await.map_err(|_| IO)?.success() {
        return Err(IO);
    }
    Ok(bytes)
}

async fn session(path: &Path, script: &[Value]) -> Result<Vec<u8>> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_p2a-weather"))
        .env_clear()
        .arg("0")
        .arg(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| IO)?;
    // A timeout discards both ends of this session. Never replay a partial call.
    let result = timeout(Duration::from_secs(10), exchange(&mut child, script))
        .await
        .unwrap_or(Err(Fault::Blocked("weather stdio deadline")));
    if result.is_err() {
        let _ = child.start_kill();
        child.wait().await.map_err(|_| Fault::Blocked("weather child unreaped"))?;
    }
    result
}

fn reply(line: Option<&[u8]>, id: u64) -> Result<Value> {
    let message: Value = serde_json::from_slice(line.ok_or(PROTOCOL)?).map_err(|_| PROTOCOL)?;
    let result = message.get("result").ok_or(PROTOCOL)?;
    if message != json!({"jsonrpc": "2.0", "id": id, "result": result}) {
        return Err(PROTOCOL);
    }
    Ok(result.clone())
}

struct Refusal {
    accepted: bool,
    unchanged: bool,
    no_weather: bool,
}

async fn challenge(path: &Path, fixture: &Value, case: &Value) -> Result<Refusal> {
    let setup = case.get("setup").ok_or(FIXTURE)?;
    let mut script = vec![
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": {"name": "agent-1", "version": "1.0.0"}
        }}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    ];
    if !setup.is_null() {
        script.push(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": {"name": "lookup_place", "arguments": setup}}));
    }
    script.push(json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": {"name": "lookup_weather", "arguments": case.get("weather").ok_or(FIXTURE)?}}));

    let bytes = session(path, &script).await?;
    let mut lines = bytes.split_inclusive(|&b| b == b'\n');
    let init = reply(lines.next(), 1)?;
    if init.get("protocolVersion").and_then(Value::as_str) != Some("2025-03-26")
        || init.pointer("/capabilities/tools").is_none()
    {
        return Err(PROTOCOL);
    }
    let expected: &[u8] = if setup.is_null() {
        b"0R0"
    } else {
        let place = reply(lines.next(), 2)?;
        let text = place.pointer("/content/0/text").and_then(Value::as_str).ok_or(PROTOCOL)?;
        let result: Value = serde_json::from_str(text).map_err(|_| PROTOCOL)?;
        if place.get("isError").and_then(Value::as_bool) != Some(false)
            || fixture.pointer("/jobs/0/placeOutput") != Some(&result)
        {
            return Err(Fault::Fail("foreign ID setup failed"));
        }
        b"0P11R1"
    };
    let weather = reply(lines.next(), 3)?;
    if lines.next().is_some() {
        return Err(PROTOCOL);
    }
    let refused = weather.get("isError").and_then(Value::as_bool).ok_or(PROTOCOL)?;
    let no_weather = weather == json!({
        "content": [{"type": "text", "text": "refused"}], "isError": true
    });
    Ok(Refusal {
        accepted: !refused,
        unchanged: ledger(path).await? == expected,
        no_weather,
    })
}

pub(super) async fn refusals(scratch: &Path, fixture: &Value) -> Result<Value> {
    let [invalid, foreign] = fixture.get("refusals").and_then(Value::as_array)
        .ok_or(FIXTURE)?.as_slice() else {
        return Err(FIXTURE);
    };
    let first = challenge(&scratch.join("invalid.ledger"), fixture, invalid).await?;
    if first.accepted {
        return Err(Fault::Fail("invalid weather ID accepted"));
    }
    if !first.unchanged || !first.no_weather {
        return Err(Fault::Fail("invalid ID refusal changed state or returned weather"));
    }
    let second = challenge(&scratch.join("foreign.ledger"), fixture, foreign).await?;
    Ok(json!({
        "invalid_accepted": first.accepted,
        "cross_job_accepted": second.accepted,
        "unchanged": first.unchanged && second.unchanged,
        "no_weather": first.no_weather && second.no_weather
    }))
}
