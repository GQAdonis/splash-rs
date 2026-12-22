//! Admission precedes the first body poll. Idle and total upload clocks are
//! independent of the outer request deadline and of socket write progress.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, TRANSFER_ENCODING};
use axum::http::{HeaderMap, StatusCode};
use futures::StreamExt;
use serde::Deserialize;
use tokio::time::{Instant, timeout_at};

use crate::{AdmissionState, ApiConfig};
use crate::admission::{Charge, Slot, overloaded};
use crate::error::ApiError;
use crate::request::{ChatBody, ParsedChat};
use crate::retained;

const IDLE: Duration = ApiConfig::IO_IDLE;
const UPLOAD_RATE: u32 = ApiConfig::UPLOAD_BYTES_PER_SECOND;
const MAX_DEPTH: usize = 128;

/// The same media type predicate serves the raw head and a mounted router.
pub(crate) fn json_type(value: &[u8]) -> bool {
    let Some(media) = value.split(|&byte| byte == b';').next() else {
        return false;
    };
    let Some((prefix, subtype)) = media.trim_ascii().split_at_checked(b"application/".len()) else {
        return false;
    };
    prefix.eq_ignore_ascii_case(b"application/")
        && (subtype.eq_ignore_ascii_case(b"json")
            || (subtype.len() > 5
                && subtype.split_last_chunk::<5>().is_some_and(|(name, suffix)| {
                    suffix.eq_ignore_ascii_case(b"+json")
                        && name.iter().all(|byte| {
                            byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(byte)
                        })
                })))
}

pub(crate) fn length(headers: &HeaderMap, limit: usize) -> Result<usize, ApiError> {
    if headers.contains_key(TRANSFER_ENCODING) {
        return Err(ApiError::invalid("transfer encoding is not supported"));
    }
    let mut lengths = headers.get_all(CONTENT_LENGTH).iter();
    let length = lengths.next()
        .and_then(|value| value.to_str().ok())
        .filter(|text| text.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|length| *length != 0 && lengths.next().is_none())
        .ok_or_else(|| ApiError::invalid("exactly one positive Content-Length is required"))?;
    let mut encodings = headers.get_all(CONTENT_ENCODING).iter();
    let mut types = headers.get_all(CONTENT_TYPE).iter();
    if encodings.next().is_some_and(|v| !v.as_bytes().trim_ascii().eq_ignore_ascii_case(b"identity"))
        || encodings.next().is_some()
        || !types.next().is_some_and(|v| json_type(v.as_bytes()))
        || types.next().is_some()
    {
        return Err(ApiError::new(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "invalid_request_error",
            "one JSON content type and identity encoding are required",
        ));
    }
    if length > limit {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "request_too_large",
            "the request body is too large",
        ));
    }
    Ok(length)
}

fn upload_timeout() -> ApiError {
    ApiError::new(StatusCode::REQUEST_TIMEOUT, "request_timeout", "HTTP upload timed out")
}

pub(crate) async fn upload(
    body: Body,
    length: usize,
    start: Instant,
    outer: Instant,
    slot: &Slot,
) -> Result<Vec<u8>, ApiError> {
    let allowance = IDLE + Duration::from_secs(length as u64) / UPLOAD_RATE;
    let total = start.checked_add(allowance).map_or(outer, |end| end.min(outer));
    let mut expiry = total.min(start + IDLE);
    let mut input = body.into_data_stream();
    let mut bytes = Vec::new();
    // Reserve address space once. Never round a large, nearly complete
    // upload up to the next power of two or grow beyond the charged length.
    bytes.try_reserve_exact(length).map_err(|_| overloaded())?;
    loop {
        // Timeout terminates this upload. No partial body is ever retried.
        let next = timeout_at(expiry, input.next()).await.map_err(|_| upload_timeout())?;
        let now = Instant::now();
        if now >= expiry {
            return Err(upload_timeout());
        }
        let Some(chunk) = next else { break };
        let chunk = chunk.map_err(|_| ApiError::invalid("incomplete request body"))?;
        if chunk.len() > length - bytes.len() {
            return Err(ApiError::invalid("request exceeds Content-Length"));
        }
        if !chunk.is_empty() {
            bytes.extend_from_slice(&chunk);
            expiry = total.min(now + IDLE);
            slot.emit(AdmissionState::Uploaded { bytes: bytes.len() });
        }
    }
    if bytes.len() != length {
        return Err(ApiError::invalid("request ended before Content-Length"));
    }
    Ok(bytes)
}

pub(crate) async fn parse(
    bytes: Vec<u8>,
    charge: Charge,
    slot: &Arc<Slot>,
) -> Result<ParsedChat, ApiError> {
    slot.blocking(move |slot| {
        let body = decode(&bytes)?;
        drop(bytes);
        let format = body.response_format().map(retained::encoded_size).transpose()?;
        let mut parsed = body.parse(slot)?;
        let compact = retained::size(&parsed.request, format)?;
        parsed.request = parsed.request.with_input_reservation(charge.for_job(compact));
        Ok(parsed)
    }).await
}

fn invalid_json() -> ApiError {
    ApiError::invalid("invalid JSON request body")
}

fn decode(bytes: &[u8]) -> Result<ChatBody, ApiError> {
    // serde_json's default recursion guard rejects the 128th container.
    // Bound every container here, including otherwise ignored fields, before
    // allowing the decoder to consume the full upstream depth.
    let mut depth = 0_usize;
    let mut quoted = false;
    let mut escaped = false;
    for &byte in bytes {
        if escaped {
            escaped = false;
        } else if quoted && byte == b'\\' {
            escaped = true;
        } else if byte == b'"' {
            quoted = !quoted;
        } else if !quoted {
            match byte {
                b'[' | b'{' if depth == MAX_DEPTH => return Err(invalid_json()),
                b'[' | b'{' => depth += 1,
                b']' | b'}' => depth = depth.checked_sub(1).ok_or_else(invalid_json)?,
                _ => {}
            }
        }
    }
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    let body = ChatBody::deserialize(&mut decoder).map_err(|_| invalid_json())?;
    decoder.end().map_err(|_| invalid_json())?;
    Ok(body)
}
