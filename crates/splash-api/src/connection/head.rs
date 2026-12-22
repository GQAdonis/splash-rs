//! Inspect physical header lines before Hyper can merge equal lengths.
//! Replay only the first request. No part of the input goes into a diagnostic.

use std::task::{Context, Poll, ready};

use tokio::net::TcpStream;

use super::{ConnectionState, receive};

// At 64 KiB upstream stops allowing displacement, but still reads longer
// heads. Use Hyper's HTTP/1 default buffer limit for the complete head.
pub(super) const HEAD_WAIT: usize = 64 * 1024;
const HEAD_MAX: usize = 8192 + 4096 * 100;

pub(super) struct Head {
    pub bytes: Vec<u8>,
    pub unread: usize,
    pub declared: usize,
}

#[derive(Clone, Copy)]
pub(super) enum Refusal {
    Malformed,
    Length,
    Transfer,
    Encoding,
    Media,
    TooLarge,
    Capacity,
}

impl Refusal {
    pub fn state(self) -> ConnectionState {
        match self {
            Self::Malformed => ConnectionState::Malformed,
            Self::Length => ConnectionState::InvalidLength,
            Self::Transfer => ConnectionState::TransferEncoding,
            Self::Encoding => ConnectionState::ContentEncoding,
            Self::Media => ConnectionState::ContentType,
            Self::TooLarge => ConnectionState::OversizedHead,
            Self::Capacity => ConnectionState::Refused,
        }
    }

    pub fn response(self) -> Vec<u8> {
        let status = match self {
            Self::Encoding | Self::Media => "415 Unsupported Media Type",
            Self::TooLarge => "431 Request Header Fields Too Large",
            Self::Capacity => "503 Service Unavailable",
            _ => "400 Bad Request",
        };
        let message = match self {
            Self::Malformed => "invalid HTTP request",
            Self::Length => "exactly one positive Content-Length header is required",
            Self::Transfer => "transfer encoding is not supported",
            Self::Encoding => "content encoding is not supported",
            Self::Media => "Content-Type must be application/json",
            Self::TooLarge => "request head exceeds the size limit",
            Self::Capacity => "HTTP connection capacity is exhausted",
        };
        let (kind, code, retry) = if matches!(self, Self::Capacity) {
            ("server_error", "frontend_overloaded", "Retry-After: 1\r\n")
        } else {
            ("invalid_request_error", "invalid_request_error", "")
        };
        let body = format!(
            r#"{{"error":{{"type":"{kind}","code":"{code}","message":"{message}"}}}}"#
        );
        format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nConnection: close\r\n{retry}Content-Length: {}\r\n\r\n{body}",
            body.len()
        ).into_bytes()
    }
}

pub(super) enum Arrival {
    Closed,
    Refuse(Refusal),
    Ready(Head),
}

pub(super) fn poll(
    socket: &TcpStream,
    bytes: &mut Vec<u8>,
    line_complete: &mut bool,
    cx: &mut Context<'_>,
) -> Poll<Arrival> {
    let mut chunk = [0; 4096];
    loop {
        let n = match ready!(receive(socket, cx, &mut chunk)) {
            Ok(0) | Err(_) => return Poll::Ready(Arrival::Closed),
            Ok(n) => n,
        };
        let start = bytes.len().saturating_sub(2);
        let Some(fresh) = chunk.get(..n) else {
            return Poll::Ready(Arrival::Closed);
        };
        bytes.extend_from_slice(fresh);
        if !*line_complete && fresh.contains(&b'\n') {
            let first = bytes.split(|&c| c == b'\n').next().unwrap_or_default();
            if line(first).and_then(request_line).is_err() {
                // This request line cannot introduce a valid HTTP/1 head.
                // Do not leave it eligible for displacement for 30 seconds.
                return Poll::Ready(Arrival::Refuse(Refusal::Malformed));
            }
            *line_complete = true;
        }
        // Scan just the newly arrived bytes plus the boundary overlap.
        let end = bytes.get(start..).and_then(|tail| {
            tail.iter().enumerate().find_map(|(i, &c)| {
                if c != b'\n' {
                    return None;
                }
                let after = tail.get(i + 1..)?;
                if after.starts_with(b"\n") {
                    Some(start + i + 2)
                } else if after.starts_with(b"\r\n") {
                    Some(start + i + 3)
                } else {
                    None
                }
            })
        });
        if let Some(end) = end.filter(|&n| n <= HEAD_MAX) {
            return Poll::Ready(match parse(bytes, end) {
                Ok(head) => Arrival::Ready(head),
                Err(reason) => Arrival::Refuse(reason),
            });
        }
        if bytes.len() >= HEAD_MAX {
            return Poll::Ready(Arrival::Refuse(Refusal::TooLarge));
        }
    }
}

fn length(value: &[u8]) -> Result<usize, Refusal> {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return Err(Refusal::Length);
    }
    std::str::from_utf8(value).ok()
        .and_then(|digits| digits.parse().ok())
        .ok_or(Refusal::Length)
}

fn line(raw: &[u8]) -> Result<&[u8], Refusal> {
    let value = raw.strip_suffix(b"\r").unwrap_or(raw);
    if value.contains(&b'\r') {
        return Err(Refusal::Malformed);
    }
    Ok(value)
}

fn request_line(first: &[u8]) -> Result<bool, Refusal> {
    let mut words = first.split(|&c| c == b' ');
    let method = words.next().ok_or(Refusal::Malformed)?;
    let target = words.next().ok_or(Refusal::Malformed)?;
    let version = words.next().ok_or(Refusal::Malformed)?;
    if words.next().is_some() || !matches!(version, b"HTTP/1.0" | b"HTTP/1.1") {
        return Err(Refusal::Malformed);
    }
    let path = target.split(|&c| c == b'?').next().ok_or(Refusal::Malformed)?;
    Ok(method == b"POST" && (path == b"/v1/chat/completions"
        || (!path.starts_with(b"/") && path.ends_with(b"/v1/chat/completions"))))
}

fn parse(raw: &[u8], end: usize) -> Result<Head, Refusal> {
    let (head, tail) = raw.split_at_checked(end).ok_or(Refusal::Malformed)?;
    let mut lines = head.split(|&c| c == b'\n');
    let first = line(lines.next().ok_or(Refusal::Malformed)?)?;
    let generation = request_line(first)?;
    let mut bytes = Vec::with_capacity(raw.len() + 19);
    bytes.extend_from_slice(first);
    bytes.extend_from_slice(b"\r\n");
    let mut declared = None;
    let mut encoding = None;
    let mut content_type = None;
    for raw in lines {
        let field = line(raw)?;
        if field.is_empty() {
            break;
        }
        let colon = field.iter().position(|&c| c == b':').ok_or(Refusal::Malformed)?;
        let (name, rest) = field.split_at_checked(colon).ok_or(Refusal::Malformed)?;
        if name.is_empty() || name.iter().any(u8::is_ascii_whitespace) {
            return Err(Refusal::Malformed);
        }
        let value = rest.strip_prefix(b":").ok_or(Refusal::Malformed)?.trim_ascii();
        if name.eq_ignore_ascii_case(b"transfer-encoding") {
            return Err(Refusal::Transfer);
        }
        if name.eq_ignore_ascii_case(b"content-length") && declared.replace(length(value)?).is_some() {
            return Err(Refusal::Length);
        }
        if generation && name.eq_ignore_ascii_case(b"content-encoding") && encoding.replace(value).is_some() {
            return Err(Refusal::Encoding);
        }
        if generation && name.eq_ignore_ascii_case(b"content-type") && content_type.replace(value).is_some() {
            return Err(Refusal::Media);
        }
        if !name.eq_ignore_ascii_case(b"connection") {
            bytes.extend_from_slice(field);
            bytes.extend_from_slice(b"\r\n");
        }
    }
    let declared = declared.unwrap_or(0);
    if generation {
        if declared == 0 {
            return Err(Refusal::Length);
        }
        if encoding.is_some_and(|v| !v.eq_ignore_ascii_case(b"identity")) {
            return Err(Refusal::Encoding);
        }
        if !content_type.is_some_and(crate::ingress::json_type) {
            return Err(Refusal::Media);
        }
    }
    bytes.extend_from_slice(b"Connection: close\r\n\r\n");
    let buffered = tail.len().min(declared);
    bytes.extend_from_slice(tail.get(..buffered).ok_or(Refusal::Malformed)?);
    Ok(Head { bytes, unread: declared - buffered, declared })
}
