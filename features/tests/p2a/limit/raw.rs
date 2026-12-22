//! One bounded HTTP/1 exchange per socket. Never retry a partially written
//! frame. All operation timeouts unwind the owning scope and close its peers.
use std::time::{Duration, Instant};

use serde_json::Value;
use splash_api::{AdmissionState as A, ConnectionEvent, ConnectionState as C};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpSocket, TcpStream};
use tokio::time::{sleep, timeout};

use super::{Fault, Live, MISSING, Request, Result, Snapshot};

const IO: Fault = Fault::Fail("loopback exchange failed");
const BAD: Fault = Fault::Fail("incomplete or invalid HTTP response");
const SHORT: Duration = Duration::from_secs(2);

pub(super) struct Peer {
    socket: TcpStream,
    pub port: u16,
}

pub(super) struct Reply {
    pub status: u16,
    pub retry: Option<u32>,
    pub data: Value,
    pub at: Instant,
}

impl Reply {
    pub fn verify(&self, status: u16) -> Result<()> {
        if self.status != status {
            return Err(Fault::Fail("wrong admission status"));
        }
        let code = self.data.pointer("/error/code").and_then(Value::as_str);
        if (status == 503 && (code != Some("frontend_overloaded") || self.retry.unwrap_or(0) == 0))
            || (status == 408 && code != Some("request_timeout"))
            || (status >= 400 && code.is_none())
        {
            return Err(Fault::Fail("wrong admission code or retry header"));
        }
        Ok(())
    }
}

pub(super) fn head(live: &Live<'_>, size: usize) -> String {
    format!("POST /v1/chat/completions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {size}\r\n\r\n", live.addr)
}

impl Peer {
    pub async fn connect(live: &Live<'_>, slow: bool) -> Result<Self> {
        let socket = TcpSocket::new_v4().map_err(|_| IO)?;
        if slow {
            socket.set_recv_buffer_size(1024).map_err(|_| MISSING)?;
        }
        let socket = timeout(SHORT, socket.connect(live.addr)).await
            .map_err(|_| IO)?.map_err(|_| IO)?;
        socket.set_nodelay(true).map_err(|_| IO)?;
        let port = socket.local_addr().map_err(|_| IO)?.port();
        Ok(Self { socket, port })
    }

    pub async fn write(&mut self, bytes: &[u8]) -> Result<()> {
        timeout(SHORT, self.socket.write_all(bytes)).await
            .map_err(|_| IO)?.map_err(|_| IO)
    }

    pub async fn post(live: &Live<'_>, size: usize) -> Result<Self> {
        let mut peer = Self::connect(live, false).await?;
        peer.write(head(live, size).as_bytes()).await?;
        Ok(peer)
    }

    pub async fn stream_started(&mut self) -> Result<()> {
        // Consume through the first SSE data prefix. A response header by
        // itself cannot establish delivery to the slow reader.
        timeout(Duration::from_secs(20), async {
            let mut bytes = Vec::new();
            let mut chunk = [0; 512];
            while bytes.len() < 8192 {
                let n = self.socket.read(&mut chunk).await.map_err(|_| IO)?;
                if n == 0 {
                    return Err(BAD);
                }
                bytes.extend_from_slice(chunk.get(..n).ok_or(BAD)?);
                if let Some(pos) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let text = std::str::from_utf8(bytes.get(..pos).ok_or(BAD)?).map_err(|_| BAD)?;
                    if !text.starts_with("HTTP/1.1 200 ") || !text.contains("text/event-stream") {
                        return Err(Fault::Fail("slow reader did not receive event stream"));
                    }
                    if bytes.get(pos + 4..).ok_or(BAD)?.windows(5).any(|w| w == b"data:") {
                        return Ok(());
                    }
                }
            }
            Err(BAD)
        }).await.map_err(|_| MISSING)?
    }

    pub async fn reply(&mut self) -> Result<Reply> {
        timeout(Duration::from_secs(65), self.read_reply()).await.map_err(|_| BAD)?
    }

    async fn read_reply(&mut self) -> Result<Reply> {
        let mut bytes = Vec::new();
        let mut buf = [0; 4096];
        while bytes.len() <= 1 << 20 {
            let n = self.socket.read(&mut buf).await.map_err(|_| IO)?;
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(buf.get(..n).ok_or(BAD)?);
        }
        let at = Instant::now();
        if bytes.len() > 1 << 20 {
            return Err(BAD);
        }
        let (headers, body) = std::str::from_utf8(&bytes).map_err(|_| BAD)?
            .split_once("\r\n\r\n").ok_or(BAD)?;
        let mut lines = headers.split("\r\n");
        let status = lines.next().and_then(|s| s.strip_prefix("HTTP/1.1 "))
            .and_then(|s| s.split_whitespace().next())
            .and_then(|s| s.parse().ok()).ok_or(BAD)?;
        let mut length = None;
        let mut retry = None;
        for line in lines {
            let (key, value) = line.split_once(':').ok_or(BAD)?;
            if key.eq_ignore_ascii_case("content-length") {
                if length.is_some() {
                    return Err(BAD);
                }
                length = Some(value.trim().parse::<usize>().map_err(|_| BAD)?);
            } else if key.eq_ignore_ascii_case("retry-after") {
                if retry.is_some() {
                    return Err(BAD);
                }
                retry = Some(value.trim().parse().map_err(|_| BAD)?);
            }
        }
        if length != Some(body.len()) {
            return Err(BAD);
        }
        let data = serde_json::from_str(body).map_err(|_| BAD)?;
        Ok(Reply { status, retry, data, at })
    }
}

pub(super) fn last(s: &Snapshot, port: u16) -> Option<ConnectionEvent> {
    s.connections.iter().rev().find(|e| e.port == port).copied()
}

pub(super) fn request(s: &Snapshot, port: u16) -> Result<&Request> {
    s.request(s.for_port(port)?)
}

pub(super) async fn wait(
    live: &Live<'_>, until: Instant, ready: impl Fn(&Snapshot) -> bool,
) -> Result<Snapshot> {
    loop {
        let s = live.observer.snapshot()?;
        if ready(&s) {
            return Ok(s);
        }
        if Instant::now() >= until {
            return Err(MISSING);
        }
        sleep(Duration::from_millis(1)).await;
    }
}

pub(super) async fn reserved(live: &Live<'_>, port: u16) -> Result<Snapshot> {
    let s = wait(live, Instant::now() + SHORT, |s| {
        request(s, port).is_ok_and(|r| r.admission.iter()
            .any(|a| matches!(a.state, A::Reserved { .. } | A::Responding { .. })))
    }).await?;
    if !request(&s, port)?.admission.iter().any(|a| matches!(a.state, A::Reserved { .. })) {
        return Err(Fault::Fail("expected reservation refused"));
    }
    Ok(s)
}

pub(super) fn balanced(r: &Request) -> bool {
    let mut slots = 0_i32;
    let mut bytes = 0_i64;
    let mut active = false;
    for event in &r.admission {
        match event.state {
            A::Acquired { .. } => slots += 1,
            A::Finished { .. } => slots -= 1,
            A::Reserved { bytes: n, .. } if !active => {
                active = true;
                bytes = n as i64;
            }
            A::Retained { bytes: n, .. } if active => bytes = n as i64,
            A::Released { bytes: n, .. } if active => {
                active = false;
                bytes -= n as i64;
            }
            A::Reserved { .. } | A::Retained { .. } | A::Released { .. } => return false,
            _ => {}
        }
        if !(0..=1).contains(&slots) || bytes < 0 {
            return false;
        }
    }
    !active && slots == 0 && bytes == 0
}

pub(super) async fn closed(live: &Live<'_>, ports: &[u16], start: Instant) -> Result<Snapshot> {
    let until = start + SHORT;
    let result = wait(live, until, |s| ports.iter().all(|&port| {
        last(s, port).is_some_and(|e| !matches!(e.state, C::Waiting | C::Serving | C::Draining))
            && !request(s, port).is_ok_and(|r| !balanced(r))
    })).await;
    let s = match result {
        Ok(s) => s,
        Err(MISSING) => {
            let s = live.observer.snapshot()?;
            for &port in ports {
                s.connection_for(port)?;
                if request(&s, port).is_ok_and(|r| !balanced(r)) {
                    return Err(Fault::Fail(super::LEAK));
                }
            }
            return Err(MISSING);
        }
        Err(err) => return Err(err),
    };
    for &port in ports {
        s.connection_for(port)?;
        let event = last(&s, port).ok_or(MISSING)?;
        if event.at > until || request(&s, port).is_ok_and(|r| r.admission.iter().any(|a| {
            matches!(a.state, A::Released { .. } | A::Finished { .. }) && a.at > until
        })) {
            return Err(Fault::Fail("late cleanup"));
        }
    }
    Ok(s)
}
