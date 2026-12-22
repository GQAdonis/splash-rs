//! Raw fixture rows run on separate sockets. A router error from a malformed
//! body cannot substitute for a physical header rejection.
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use splash_api::{AdmissionState as A, ConnectionState as C};
use splash_core::FrameType;
use tokio::time::timeout;

use super::raw::{Peer, Reply, closed, head, last, request};
use super::{Checks, Fault, Live, MISSING, Result, Snapshot};

#[derive(Serialize, Deserialize)]
pub(super) struct Row {
    status: u16,
    reserved: usize,
    uploaded: usize,
    dispatches: usize,
    released: bool,
    physical_rejection: bool,
    prompt_tokens: Option<u32>,
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key).and_then(Value::as_str).ok_or(MISSING)
}

pub(super) fn successful(s: &Snapshot, port: u16, reply: &Reply) -> Result<u32> {
    reply.verify(200)?;
    let r = request(s, port)?;
    let id = text(&reply.data, "id")?;
    if id.strip_prefix("chatcmpl-") != Some(s.for_port(port)?)
        || text(&reply.data, "object")? != "chat.completion"
        || !reply.data.pointer("/choices/0/finish_reason").and_then(Value::as_str)
            .is_some_and(|reason| matches!(reason, "stop" | "length"))
        || r.count(FrameType::Request) != 1
    {
        return Err(Fault::Fail("incomplete or misrouted admission follow-up"));
    }
    let done = r.done()?;
    if done.prompt_tokens == 0 || done.completion_tokens == 0 || done.reason > 1 {
        return Err(Fault::Fail("invalid native follow-up completion"));
    }
    Ok(done.prompt_tokens)
}

async fn finish(
    live: &Live<'_>, mut peer: Peer, expected: u16, rejection: Option<C>,
) -> Result<Row> {
    let reply = peer.reply().await?;
    reply.verify(expected)?;
    let port = peer.port;
    drop(peer);
    let s = closed(live, &[port], reply.at).await?;
    let seq = s.connection_for(port)?;
    let end = last(&s, port).ok_or(MISSING)?;
    if end.holders != 0 || end.state != rejection.unwrap_or(C::Released) {
        return Err(Fault::Fail("wrong refusal stage or remaining holder"));
    }
    live.observer.ensure_released()?;
    let mut row = Row {
        status: reply.status, reserved: 0, uploaded: 0, dispatches: 0,
        released: true, physical_rejection: rejection.is_some(), prompt_tokens: None,
    };
    if rejection.is_some() {
        if s.requests.values().flat_map(|r| &r.admission).any(|a| a.connection == Some(seq))
            || s.connections.iter().any(|e| e.seq == seq && e.state == C::Serving)
        {
            return Err(Fault::Fail("invalid header reached router"));
        }
        return Ok(row);
    }
    let r = request(&s, port)?;
    row.dispatches = r.count(FrameType::Request);
    if expected != 200 && (!r.core.is_empty() || !r.frames.is_empty()) {
        return Err(Fault::Fail("rejected input reached generation"));
    }
    for event in &r.admission {
        match event.state {
            A::Reserved { bytes, total } if total == bytes => row.reserved = bytes,
            A::Uploaded { bytes } if bytes > row.uploaded && bytes <= row.reserved => {
                row.uploaded = bytes;
            }
            A::Reserved { .. } | A::Uploaded { .. } => {
                return Err(Fault::Fail("incorrect upload accounting"));
            }
            _ => {}
        }
    }
    if expected == 200 {
        row.prompt_tokens = Some(successful(&s, port, &reply)?);
    }
    Ok(row)
}

impl Row {
    pub fn compare(&self, checks: &mut Checks, status: u16, physical: bool) -> Result<()> {
        checks.require(self.status == status && self.physical_rejection == physical
            && self.dispatches == usize::from(status == 200) && self.released,
            "incorrect admission stage status dispatch or cleanup")?;
        let charged = matches!(status, 200 | 400) && !physical;
        checks.require(self.reserved == self.uploaded && (self.uploaded > 0) == charged,
            "wrong body accounting")
    }
}

pub(super) async fn follow(live: &Live<'_>, seed: &str) -> Result<Row> {
    let mut peer = Peer::post(live, seed.len()).await?;
    peer.write(seed.as_bytes()).await?;
    let row = finish(live, peer, 200, None).await?;
    row.compare(&mut Checks::default(), 200, false)?;
    if row.uploaded != seed.len() {
        return Err(Fault::Fail("wrong follow-up body length"));
    }
    Ok(row)
}

async fn padded(live: &Live<'_>, seed: &str, length: usize, status: u16) -> Result<Row> {
    let mut peer = Peer::post(live, length).await?;
    let prefix = seed.strip_suffix('}').ok_or(MISSING)?;
    let padding = vec![b' '; 64 * 1024];
    let mut remaining = length.checked_sub(seed.len()).ok_or(MISSING)?;
    timeout(Duration::from_secs(60), async {
        peer.write(prefix.as_bytes()).await?;
        while remaining != 0 {
            let n = remaining.min(padding.len());
            peer.write(padding.get(..n).ok_or(MISSING)?).await?;
            remaining -= n;
        }
        peer.write(b"}").await
    }).await.map_err(|_| Fault::Fail("edge upload stalled"))??;
    finish(live, peer, status, None).await
}

#[derive(Serialize, Deserialize)]
pub(super) struct Edge {
    cap: usize,
    accepted: Row,
    rejected: Row,
    recovery: Row,
}

impl Edge {
    pub fn compare(&self, checks: &mut Checks, cap: usize) -> Result<()> {
        self.accepted.compare(checks, 200, false)?;
        self.rejected.compare(checks, 413, false)?;
        self.recovery.compare(checks, 200, false)?;
        checks.require(self.cap == cap && self.accepted.uploaded == cap
            && self.accepted.prompt_tokens.is_some()
            && self.accepted.prompt_tokens == self.recovery.prompt_tokens,
            "incorrect body limit or padding reached inference")
    }
}

pub(super) async fn edge(live: &Live<'_>, seed: &str, cap: usize) -> Result<Edge> {
    let accepted = padded(live, seed, cap, 200).await?;
    let rejected = padded(live, seed, cap + 1, 413).await?;
    let recovery = follow(live, seed).await?;
    let result = Edge { cap, accepted, rejected, recovery };
    result.compare(&mut Checks::default(), cap)?;
    Ok(result)
}

const EXPECT: [(u16, Option<C>); 15] = [
    (400, Some(C::InvalidLength)), (400, Some(C::InvalidLength)),
    (400, Some(C::InvalidLength)), (400, Some(C::InvalidLength)),
    (400, Some(C::TransferEncoding)), (200, None), (415, Some(C::ContentType)),
    (415, Some(C::ContentEncoding)), (415, Some(C::ContentType)),
    (200, None), (400, None), (403, None), (403, None), (400, None), (400, None),
];

fn fixture(live: &Live<'_>, inputs: &Value, index: usize) -> Result<String> {
    let (key, i) = if index < 5 { ("rawFraming", index) } else { ("contentTypes", index - 5) };
    let group = inputs.get(key).ok_or(MISSING)?;
    let case = group.get("cases").and_then(|v| v.get(i)).ok_or(MISSING)?;
    let mut data = text(group, "path")?.to_owned();
    let common = group.get("common").and_then(Value::as_array).ok_or(MISSING)?;
    let headers = case.get("headers").and_then(Value::as_array).ok_or(MISSING)?;
    for line in common.iter().chain(headers) {
        let line = line.as_str().ok_or(MISSING)?;
        data.push_str("\r\n");
        data.push_str(line);
        if line == "Host: 127.0.0.1" {
            data.push(':');
            data.push_str(&live.addr.port().to_string());
        }
    }
    data.push_str("\r\n\r\n");
    data.push_str(text(if index < 5 { case } else { group }, "body")?);
    Ok(data)
}

fn extra(live: &Live<'_>, seed: &str, index: usize) -> Result<String> {
    let prefix = seed.strip_suffix('}').ok_or(MISSING)?;
    let body = match index {
        // Count the outer object. Only the ignored metadata changes depth.
        9 | 10 => {
            let n = if index == 9 { 127 } else { 128 };
            format!("{prefix},\"metadata\":{}0{}}}", "[".repeat(n), "]".repeat(n))
        }
        13 => format!("{prefix},\"priority\":\"foreground\"}}"),
        14 => format!("{prefix},\"cache_salt\":\"client\"}}"),
        _ => seed.to_owned(),
    };
    let header = head(live, body.len());
    let header = match index {
        7 => header.replace("Connection:", "Content-Encoding: gzip\r\nConnection:"),
        8 => header.replace("application/json", "text/plain"),
        11 => header.replace("Connection:", "Origin: null\r\nConnection:"),
        12 => header.replace(&live.addr.to_string(), "fixture.invalid"),
        _ => header,
    };
    Ok(header + &body)
}

pub(super) async fn variants(live: &Live<'_>, inputs: &Value, seed: &str) -> Result<Vec<Row>> {
    let mut rows = Vec::new();
    for (index, (status, rejection)) in EXPECT.into_iter().enumerate() {
        let data = if index < 7 { fixture(live, inputs, index)? } else { extra(live, seed, index)? };
        let mut peer = Peer::connect(live, false).await?;
        peer.write(data.as_bytes()).await?;
        let row = finish(live, peer, status, rejection).await?;
        row.compare(&mut Checks::default(), status, rejection.is_some())?;
        rows.push(row);
        rows.push(follow(live, seed).await?);
    }
    Ok(rows)
}

pub(super) fn compare(rows: &[Row], checks: &mut Checks) -> Result<()> {
    checks.witness(rows.len() == EXPECT.len() * 2, "missing framing or recovery case")?;
    for (pair, (status, rejection)) in rows.chunks_exact(2).zip(EXPECT) {
        let [row, follow] = pair else { return Err(MISSING) };
        row.compare(checks, status, rejection.is_some())?;
        follow.compare(checks, 200, false)?;
    }
    Ok(())
}
