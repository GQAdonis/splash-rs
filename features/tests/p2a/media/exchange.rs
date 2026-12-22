//! Split a real HTTP/1 request at the header boundary so the gateway can
//! name the selected connection before any document becomes available.
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::DocumentWitness;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

use super::{Fault, Live, RECORD, Request, Result, released_id};

const HTTP: Fault = Fault::Fail("invalid media exchange");
const MAX: usize = 1 << 20;

pub(super) struct Reply {
    pub request: Request,
    pub status: u16,
    pub body: Value,
    pub elapsed_ns: u64,
}

pub(super) async fn post(
    service: &Live<'_>,
    body: &[u8],
    witness: Option<DocumentWitness>,
    target: &mut Value,
) -> Result<Reply> {
    // A timeout drops the socket. No partial POST is ever resumed or retried.
    timeout(Duration::from_secs(610), async {
        let started = Instant::now();
        let mut socket = TcpStream::connect(service.addr).await.map_err(|_| HTTP)?;
        let port = socket.local_addr().map_err(|_| RECORD)?.port();
        if socket.peer_addr().map_err(|_| RECORD)? != service.addr {
            return Err(HTTP);
        }
        let head = format!(
            "POST /v1/chat/completions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
            service.addr, body.len(),
        );
        socket.write_all(head.as_bytes()).await.map_err(|_| HTTP)?;
        let id = timeout(Duration::from_secs(2), async {
            loop {
                let snapshot = service.observer.snapshot()?;
                if let Ok(id) = snapshot.for_port(port) {
                    let seq = snapshot.connection_for(port)?;
                    if !snapshot.request(id)?.admission.iter().any(|a| {
                        a.at >= started && a.connection == Some(seq)
                            && matches!(a.state, AdmissionState::Received)
                    }) {
                        return Err(RECORD);
                    }
                    *target = json!({"port":port, "seq":seq, "id":id});
                    return Ok(id.to_owned());
                }
                sleep(Duration::from_millis(1)).await;
            }
        }).await.map_err(|_| RECORD)??;
        if let Some(witness) = witness {
            service.observer.bind_document(port, &id, witness)?;
        }
        socket.write_all(body).await.map_err(|_| HTTP)?;
        let mut raw = Vec::new();
        socket.take((MAX + 1) as u64).read_to_end(&mut raw).await.map_err(|_| HTTP)?;
        let elapsed_ns = started.elapsed().as_nanos().try_into().map_err(|_| RECORD)?;
        let (status, body) = parse(&raw)?;
        if status == 200 && body.get("id").and_then(Value::as_str)
            .and_then(|s| s.strip_prefix("chatcmpl-")) != Some(id.as_str())
        {
            return Err(HTTP);
        }
        let request = released_id(service, &id).await?;
        if service.observer.snapshot()?.for_port(port)? != id
            || !request.admission.iter().any(|a| {
                matches!(a.state, AdmissionState::Responding { status: s } if s == status)
            })
        {
            return Err(HTTP);
        }
        Ok(Reply { request, status, body, elapsed_ns })
    }).await.map_err(|_| HTTP)?
}

fn parse(raw: &[u8]) -> Result<(u16, Value)> {
    if raw.len() > MAX {
        return Err(HTTP);
    }
    let (head, body) = std::str::from_utf8(raw).map_err(|_| HTTP)?
        .split_once("\r\n\r\n").ok_or(HTTP)?;
    let mut lines = head.split("\r\n");
    let status = lines.next().and_then(|s| s.strip_prefix("HTTP/1.1 "))
        .and_then(|s| s.split_whitespace().next())
        .and_then(|s| s.parse().ok()).ok_or(HTTP)?;
    let mut length = None;
    let mut json_type = false;
    for line in lines {
        let (name, value) = line.split_once(':').ok_or(HTTP)?;
        if name.eq_ignore_ascii_case("content-length") {
            if length.replace(value.trim().parse::<usize>().map_err(|_| HTTP)?).is_some() {
                return Err(HTTP);
            }
        } else if name.eq_ignore_ascii_case("content-type") {
            if json_type || value.split(';').next().map(str::trim) != Some("application/json") {
                return Err(HTTP);
            }
            json_type = true;
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            return Err(HTTP);
        }
    }
    if !json_type || length != Some(body.len()) {
        return Err(HTTP);
    }
    Ok((status, serde_json::from_str(body).map_err(|_| HTTP)?))
}
