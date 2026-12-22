//! Requester-only view of actual HTTP and Attach errors. Parse independently
//! of splash-core's decoder, which can supply defaults for missing fields.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde::{Deserialize, Deserializer};
use serde_json::Value;
use splash_core::AttachWitness;

use crate::p2a::live::Wire;
use super::{Fault, Result, num, text};

pub(super) const CLASS: Fault = Fault::Fail("wrong native error or envelope");
const ABSENT: Fault = Fault::Blocked("missing requester transport observation");
const BUSY: Fault = Fault::Fail("wrong overload envelope or Retry-After");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<T> {
    error: T,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Overload {
    message: String,
    r#type: String,
    code: String,
    retry_after_seconds: u32,
}

// Missing means inapplicable. An explicit null is a malformed delay.
fn delay<'de, D: Deserializer<'de>>(input: D) -> std::result::Result<Option<u32>, D::Error> {
    u32::deserialize(input).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Deadline {
    pub message: String,
    r#type: String,
    code: String,
    pub engine_code: String,
    pub retryable: bool,
    #[serde(default, deserialize_with = "delay")]
    pub retry_after_seconds: Option<u32>,
}

impl Deadline {
    fn decode(payload: &[u8], reference: &Value) -> Result<Self> {
        let error = serde_json::from_slice::<Envelope<Self>>(payload).map_err(|_| CLASS)?.error;
        if error.r#type != text(reference, "/type")? || error.code != text(reference, "/code")?
            || error.engine_code != text(reference, "/engine_code")? || error.message.is_empty()
            || error.retryable != error.retry_after_seconds.is_some()
        {
            return Err(CLASS);
        }
        Ok(error)
    }
}

fn retry<'a>(mut values: impl Iterator<Item = &'a [u8]>) -> Result<Option<u32>> {
    let Some(bytes) = values.next() else { return Ok(None) };
    if values.next().is_some() || bytes.len() > 10 || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(CLASS);
    }
    std::str::from_utf8(bytes).ok().and_then(|s| s.parse().ok()).map(Some).ok_or(CLASS)
}

fn overload(status: u16, header: Option<u32>, body: &[u8], reference: &Value) -> Result<u32> {
    let error = serde_json::from_slice::<Envelope<Overload>>(body).map_err(|_| BUSY)?.error;
    let seconds = error.retry_after_seconds;
    if u64::from(status) != num(reference, "status")?
        || error.message != "request queue is full" || error.code != text(reference, "/code")?
        || error.r#type != text(reference, "/type")? || seconds == 0 || Some(seconds) != header
    {
        return Err(BUSY);
    }
    Ok(seconds)
}

fn direct(wire: &Wire) -> Result<Option<u32>> {
    wire.json()?;
    retry(wire.headers.get_all("retry-after").iter().map(|value| value.as_bytes()))
}

pub(super) fn http_busy(wire: &Wire, reference: &Value) -> Result<u32> {
    overload(wire.status, direct(wire)?, &wire.body, reference)
}

pub(super) fn http_deadline(wire: &Wire, reference: &Value) -> Result<Deadline> {
    let header = direct(wire)?;
    let error = Deadline::decode(&wire.body, reference)?;
    if u64::from(wire.status) != num(reference, "status")? || header != error.retry_after_seconds {
        return Err(CLASS);
    }
    Ok(error)
}

struct Headers {
    at: Instant,
    status: u16,
    retry: Result<Option<u32>>,
}

struct Body {
    at: Instant,
    streamed: bool,
    payload: Option<Vec<u8>>,
}

#[derive(Default)]
pub(super) struct Witness {
    headers: OnceLock<Headers>,
    body: OnceLock<Body>,
    repeated: AtomicBool,
}

impl AttachWitness for Witness {
    fn response(&self, status: u16, retry_after: &[&[u8]]) {
        let head = Headers { at: Instant::now(), status, retry: retry(retry_after.iter().copied()) };
        if self.headers.set(head).is_err() {
            self.repeated.store(true, Ordering::Release);
        }
    }

    fn error_body(&self, streamed: bool, json: &[u8]) {
        // Match the live SSE parser's line bound. Never truncate a comparison.
        let payload = (json.len() <= 1 << 20).then(|| json.to_vec());
        if self.body.set(Body { at: Instant::now(), streamed, payload }).is_err() {
            self.repeated.store(true, Ordering::Release);
        }
    }
}

impl Witness {
    fn read(&self, start: Instant, end: Instant, streamed: bool) -> Result<(&Headers, &Body)> {
        if self.repeated.load(Ordering::Acquire) {
            return Err(CLASS);
        }
        let head = self.headers.get().ok_or(ABSENT)?;
        let body = self.body.get().ok_or(ABSENT)?;
        if body.streamed != streamed || !(start..=end).contains(&head.at)
            || !(head.at..=end).contains(&body.at)
        {
            return Err(CLASS);
        }
        Ok((head, body))
    }

    pub(super) fn busy(&self, start: Instant, end: Instant, reference: &Value) -> Result<u32> {
        let (head, body) = self.read(start, end, false)?;
        overload(head.status, head.retry?, body.payload.as_deref().ok_or(ABSENT)?, reference)
    }

    pub(super) fn deadline(
        &self, start: Instant, end: Instant, reference: &Value,
    ) -> Result<(Instant, Deadline)> {
        let (head, body) = self.read(start, end, true)?;
        if head.status != 200 || head.retry?.is_some() {
            return Err(CLASS);
        }
        Ok((body.at, Deadline::decode(body.payload.as_deref().ok_or(ABSENT)?, reference)?))
    }
}
