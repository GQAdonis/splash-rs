//! One-shot loopback HTTP relay for the pinned Liter client. Preserve request
//! bytes and stream the actual gateway body as it arrives. Connection-close
//! framing lets the observer separate consecutive turns without a second
//! HTTP framework, and keeps UAR credentials local to this connection.
use std::net::Ipv4Addr;
use std::path::Path;

use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::super::live::{Live, Wire};
use super::{Fault, Result, client, service};

const RELAY: Fault = Fault::Fail("invalid provider exchange");
const UNAVAILABLE: Fault = Fault::Blocked("loopback observation unavailable");

pub(super) struct Exchange {
    pub body: Value,
    pub wire: Wire,
}

pub(super) async fn observe(
    live: &Live<'_>, dir: &Path, index: usize, fixture: &Value, job: &Value,
) -> Result<(client::Run, Vec<Exchange>)> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.map_err(|_| UNAVAILABLE)?;
    let addr = listener.local_addr().map_err(|_| UNAVAILABLE)?;
    let mut exchanges = Vec::new();
    let mut accepted = 0;
    let run = {
        let scope = service::with_uar(dir, index, addr, &live.model, async |uar, token| {
            client::run(uar, token, &live.model, fixture, job).await
        });
        tokio::pin!(scope);
        // The only cancellable side is the relay. Its socket and any
        // unfinished gateway body close together, with no retry or reuse.
        tokio::select! {
            biased;
            failure = relay(listener, live, &mut exchanges, &mut accepted) => {
                // UAR owns the local tools. Always drain its shutdown and reap.
                let _ = scope.await?;
                return Err(failure);
            }
            result = &mut scope => result?,
        }
    };
    if accepted != exchanges.len() || accepted != 3 {
        return Err(Fault::Fail("extra or missing provider turn"));
    }
    Ok((run, exchanges))
}

async fn relay(
    listener: TcpListener, live: &Live<'_>, exchanges: &mut Vec<Exchange>, accepted: &mut usize,
) -> Fault {
    loop {
        let Ok((mut socket, peer)) = listener.accept().await else {
            return UNAVAILABLE;
        };
        *accepted += 1;
        if *accepted > 3 || !peer.ip().is_loopback() {
            return Fault::Fail("unexpected provider connection");
        }
        match forward(&mut socket, live).await {
            Ok(exchange) => exchanges.push(exchange),
            Err(fault) => return fault,
        }
    }
}

async fn forward(socket: &mut TcpStream, live: &Live<'_>) -> Result<Exchange> {
    let bytes = read_post(socket).await?;
    let body: Value = serde_json::from_slice(&bytes).map_err(|_| RELAY)?;
    if body.get("model").and_then(Value::as_str) != Some(live.model.as_str())
        || body.get("stream") != Some(&json!(true))
        || body.pointer("/stream_options/include_usage") != Some(&json!(true))
    {
        return Err(Fault::Fail("unexpected provider model or stream settings"));
    }
    let mut stream = live.open_bytes(bytes).await?;
    let status = stream.wire.status;
    let media = stream.wire.headers.get("content-type").and_then(|v| v.to_str().ok())
        .ok_or(RELAY)?;
    if status != 200 || media.split(';').next() != Some("text/event-stream") {
        return Err(Fault::Fail("gateway rejected agent request"));
    }
    let headers = format!("HTTP/1.1 {status} OK\r\nContent-Type: {media}\r\nConnection: close\r\n\r\n");
    socket.write_all(headers.as_bytes()).await.map_err(|_| RELAY)?;
    let mut offset = 0;
    while stream.read().await? {
        let next = stream.wire.body.get(offset..).ok_or(RELAY)?;
        socket.write_all(next).await.map_err(|_| RELAY)?;
        offset = stream.wire.body.len();
    }
    Ok(Exchange { body, wire: stream.wire })
}

async fn read_post(socket: &mut TcpStream) -> Result<Vec<u8>> {
    let mut buffer = Vec::new();
    let mut chunk = [0; 8192];
    let start = loop {
        let n = socket.read(&mut chunk).await.map_err(|_| RELAY)?;
        if n == 0 {
            return Err(RELAY);
        }
        buffer.extend_from_slice(chunk.get(..n).ok_or(RELAY)?);
        if let Some(end) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
            break end + 4;
        }
        if buffer.len() > 32 << 10 {
            return Err(RELAY);
        }
    };
    let mut lines = std::str::from_utf8(buffer.get(..start).ok_or(RELAY)?)
        .map_err(|_| RELAY)?.lines();
    if lines.next() != Some("POST /v1/chat/completions HTTP/1.1") {
        return Err(RELAY);
    }
    let mut length = None;
    let mut json = false;
    for line in lines.filter(|line| !line.is_empty()) {
        let (key, value) = line.split_once(':').ok_or(RELAY)?;
        match key.to_ascii_lowercase().as_str() {
            "content-length" if length.is_none() => {
                length = Some(value.trim().parse::<usize>().map_err(|_| RELAY)?);
            }
            "content-type" if !json && value.trim() == "application/json" => json = true,
            "content-type" | "content-length" | "transfer-encoding" | "content-encoding" => {
                return Err(RELAY);
            }
            _ => {}
        }
    }
    let length = length.filter(|n| json && (1..=128 << 20).contains(n)).ok_or(RELAY)?;
    let mut body = buffer.split_off(start);
    while body.len() < length {
        let n = socket.read(&mut chunk).await.map_err(|_| RELAY)?;
        if n == 0 {
            return Err(RELAY);
        }
        body.extend_from_slice(chunk.get(..n).ok_or(RELAY)?);
    }
    if body.len() != length {
        return Err(RELAY);
    }
    Ok(body)
}
