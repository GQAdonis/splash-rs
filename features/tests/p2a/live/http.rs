//! Payloads stay in memory. Keep SSE frame boundaries independent of HTTP
//! chunk boundaries and associate each frame with its last received byte.
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use reqwest::header::HeaderMap;
use reqwest::{Client, RequestBuilder, Response};
use serde_json::Value;
use splash_api::AdmissionState;

use super::super::observe::Snapshot;
use super::{Fault, Live, Result};

const HTTP: Fault = Fault::Fail("live HTTP exchange failed");
const SSE: Fault = Fault::Fail("invalid live SSE framing");
const ID: Fault = Fault::Fail("missing or inconsistent completion identity");

pub(super) fn client() -> Result<Client> {
    Client::builder()
        .http1_only()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .retry(reqwest::retry::never())
        .pool_max_idle_per_host(0)
        .timeout(Duration::from_secs(610))
        .build()
        .map_err(|_| Fault::Blocked("loopback client unavailable"))
}

pub(super) async fn get(client: &Client, addr: SocketAddr, path: &'static str) -> Result<Wire> {
    let request = client.get(format!("http://{addr}{path}")).timeout(Duration::from_secs(35));
    send(addr, request).await?.finish().await
}

impl Live<'_> {
    pub async fn status(&self) -> Result<Value> {
        get(&self.client, self.addr, "/status").await?.success_json()
    }

    pub async fn ready(&self) -> Result<Wire> {
        get(&self.client, self.addr, "/ready").await
    }

    pub async fn chat(&self, body: &Value) -> Result<Wire> {
        self.open(body).await?.finish().await
    }

    /// Preserve a fixture's exact field order, duplicates and byte count.
    pub async fn open_bytes(&self, body: Vec<u8>) -> Result<Stream> {
        let url = format!("http://{}/v1/chat/completions", self.addr);
        let request = self.client.post(url).header("content-type", "application/json").body(body);
        send(self.addr, request).await
    }

    /// No implicit model selection, stream options, credentials or resubmission.
    pub async fn open(&self, body: &Value) -> Result<Stream> {
        self.open_bytes(serde_json::to_vec(body).map_err(|_| HTTP)?).await
    }
}

pub struct Wire {
    pub started: Instant,
    pub headers_at: Instant,
    pub finished: Option<Instant>,
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
    /// Arrival and cumulative end offset of each received body fragment.
    pub chunks: Vec<(Instant, usize)>,
}

pub struct Event {
    pub at: Instant,
    /// None represents a literal `[DONE]`. Preserve all markers and errors.
    pub data: Option<Value>,
}

pub struct Stream {
    pub wire: Wire,
    response: Response,
    cursor: usize,
}

async fn send(addr: SocketAddr, request: RequestBuilder) -> Result<Stream> {
    let started = Instant::now();
    let response = request.send().await.map_err(|_| HTTP)?;
    let headers_at = Instant::now();
    if response.remote_addr() != Some(addr) {
        return Err(Fault::Fail("wrong HTTP peer"));
    }
    let wire = Wire {
        started,
        headers_at,
        finished: None,
        status: response.status().as_u16(),
        headers: response.headers().clone(),
        body: Vec::new(),
        chunks: Vec::new(),
    };
    Ok(Stream { wire, response, cursor: 0 })
}

impl Stream {
    /// Dropping an unfinished stream closes this one-shot connection.
    pub async fn read(&mut self) -> Result<bool> {
        if self.wire.finished.is_some() {
            return Ok(false);
        }
        let chunk = self.response.chunk().await.map_err(|_| HTTP)?;
        let at = Instant::now();
        let Some(bytes) = chunk else {
            self.wire.finished = Some(at);
            return Ok(false);
        };
        // A faulty terminal sequence must not exhaust the runner.
        if self.wire.body.len().saturating_add(bytes.len()) > 64 << 20
            || self.wire.chunks.len() >= 1 << 20
        {
            return Err(Fault::Blocked("response observation capacity exhausted"));
        }
        self.wire.body.extend_from_slice(bytes.as_ref());
        self.wire.chunks.push((at, self.wire.body.len()));
        Ok(true)
    }

    /// Observe a real start before interrupting an owned process or client.
    /// EOF and `[DONE]` are different observations.
    pub async fn next_event(&mut self) -> Result<Option<Event>> {
        loop {
            if let Some(event) = self.wire.event(&mut self.cursor)? {
                return Ok(Some(event));
            }
            if !self.read().await? {
                return self.wire.event(&mut self.cursor);
            }
        }
    }

    /// Retain earlier fragments even if next_event already consumed them.
    pub async fn finish(mut self) -> Result<Wire> {
        while self.read().await? {}
        Ok(self.wire)
    }
}

impl Wire {
    fn media_type(&self) -> Option<&str> {
        let value = self.headers.get("content-type")?.to_str().ok()?;
        value.split(';').next().map(str::trim)
    }

    pub fn json(&self) -> Result<Value> {
        if self.finished.is_none() || self.media_type() != Some("application/json") {
            return Err(Fault::Fail("incomplete or non-JSON response"));
        }
        serde_json::from_slice(&self.body).map_err(|_| Fault::Fail("invalid response JSON"))
    }

    pub fn success_json(&self) -> Result<Value> {
        if self.status != 200 {
            return Err(Fault::Fail("unexpected HTTP status"));
        }
        self.json()
    }

    pub fn events(&self) -> Result<Vec<Event>> {
        if self.finished.is_none() {
            return Err(SSE);
        }
        let mut events = Vec::new();
        let mut cursor = 0;
        while let Some(event) = self.event(&mut cursor)? {
            events.push(event);
        }
        Ok(events)
    }

    // The adopted wire format emits a single data field per event. Keep
    // empty-delta keepalives for the caller to classify. Never stop at DONE.
    fn event(&self, cursor: &mut usize) -> Result<Option<Event>> {
        if self.media_type() != Some("text/event-stream") {
            return Err(SSE);
        }
        let rest = self.body.get(*cursor..).ok_or(SSE)?;
        let mut offset = 0;
        let mut data: Option<&[u8]> = None;
        for line in rest.split_inclusive(|byte| *byte == b'\n') {
            offset += line.len();
            let Some(line) = line.strip_suffix(b"\n") else { break };
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.is_empty() {
                *cursor += offset;
                let pos = self.chunks.partition_point(|(_, end)| *end < *cursor);
                let (at, _) = self.chunks.get(pos).ok_or(SSE)?;
                let data = match data.ok_or(SSE)? {
                    b"[DONE]" => None,
                    bytes => Some(serde_json::from_slice(bytes).map_err(|_| SSE)?),
                };
                return Ok(Some(Event { at: *at, data }));
            }
            let bytes = line.strip_prefix(b"data:").ok_or(SSE)?;
            if data.replace(bytes.strip_prefix(b" ").unwrap_or(bytes)).is_some() {
                return Err(SSE);
            }
        }
        if !rest.is_empty() && self.finished.is_some() {
            return Err(SSE);
        }
        Ok(None)
    }

    /// Return the bare admission ID. Successful concurrent responses must
    /// identify themselves. A serialized HTTP error has no completion ID.
    pub fn request_id(&self, snapshot: &Snapshot) -> Result<String> {
        if self.status != 200 {
            return snapshot.request_id_between(self.started, self.headers_at).map(str::to_owned);
        }
        let mut identity: Option<String> = None;
        let mut observe = |value: &Value| -> Result<()> {
            let id = value.get("id").and_then(Value::as_str)
                .and_then(|id| id.strip_prefix("chatcmpl-")).ok_or(ID)?;
            if id.len() != 32 || !id.bytes().all(|byte| byte.is_ascii_hexdigit())
                || identity.as_deref().is_some_and(|known| known != id)
            {
                return Err(ID);
            }
            identity.get_or_insert_with(|| id.to_owned());
            Ok(())
        };
        if self.media_type() == Some("text/event-stream") {
            for value in self.events()?.into_iter().filter_map(|event| event.data) {
                if value.get("error").is_none() {
                    observe(&value)?;
                }
            }
        } else {
            observe(&self.json()?)?;
        }
        let id = identity.ok_or(ID)?;
        if !snapshot.request(&id)?.admission.iter().any(|event| {
            matches!(event.state, AdmissionState::Received)
                && (self.started..=self.headers_at).contains(&event.at)
        }) {
            return Err(ID);
        }
        Ok(id)
    }
}
