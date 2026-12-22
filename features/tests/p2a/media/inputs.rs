//! Build each refusal from the authenticated bundle. Never decode the
//! oversized rasters. The JPEG inputs are reviewed grayscale images with
//! no embedded previews. Read the SOF and count actual scan segments.
use std::process::Stdio;
use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

use super::super::fixtures::hex;
use super::guards::{self, Guard};
use super::{Context, Fault, INPUT, Result, number, text};

const FILE_CAP: usize = 32 * 1024 * 1024;
const EXPANDED: usize = FILE_CAP + 1;

pub(super) struct Input {
    pub body: Vec<u8>,
    pub reason: String,
    pub expected: Vec<Guard>,
}

impl Input {
    fn encode(body: Value, reason: &str, expected: Vec<Guard>) -> Result<Self> {
        let body = serde_json::to_vec(&body).map_err(|_| INPUT)?;
        if body.len() >= 128 << 20 {
            return Err(INPUT);
        }
        Ok(Self { body, reason: reason.into(), expected })
    }
}

pub(super) async fn prepare(ctx: &Context, index: usize) -> Result<Input> {
    let reference = ctx.fixtures.json("media/index.json")?;
    if index < 4 {
        let mut doc = ctx.fixtures.json("media/document-request.json")?;
        let part = doc.pointer_mut("/messages/0/content/1").ok_or(INPUT)?;
        let (reason, actual, maximum) = match index {
            0 => {
                let pdf = ctx.fixtures.bytes("media/overflow.pdf")?;
                // The authenticated blank fixture has a single flat page tree.
                let marker = b"/Type /Page /Parent 2 0 R";
                let pages = pdf.windows(marker.len()).filter(|w| *w == marker).count();
                if pages != 65 {
                    return Err(INPUT);
                }
                let encoded = STANDARD.encode(pdf);
                *part.pointer_mut("/file/file_data").ok_or(INPUT)? =
                    json!(format!("data:application/pdf;base64,{encoded}"));
                ("PDF processing exceeded a resource limit", pages as u64, 64)
            }
            1 | 2 => {
                let path = if index == 1 { "/rejections/malformed/file" } else { "/rejections/remote/file" };
                *part.get_mut("file").ok_or(INPUT)? = reference.pointer(path).ok_or(INPUT)?.clone();
                if index == 1 {
                    ("invalid PDF document", 0, 0)
                } else {
                    (text(&reference, "/preDecodeRejections/cases/0/reason")?, 1, 0)
                }
            }
            _ => {
                let field = reference.pointer("/preDecodeRejections/cases/0/add")
                    .and_then(|add| add.get("/messages/0/content/1/file/file_id")).ok_or(INPUT)?;
                part.get_mut("file").and_then(Value::as_object_mut).ok_or(INPUT)?
                    .insert("file_id".into(), field.clone());
                (text(&reference, "/preDecodeRejections/cases/0/reason")?, 1, 0)
            }
        };
        return Input::encode(doc, reason, vec![Guard(index as u8 + 1, actual, maximum)]);
    }
    let case = reference.pointer("/preDecodeRejections/cases")
        .and_then(|cases| cases.get(index - 3)).ok_or(INPUT)?.clone();
    let path = format!("media/{}", text(&case, "/input")?);
    let source = ctx.fixtures.bytes(&path)?;
    let bytes = if index == 5 { unpack(source).await? } else { source.to_vec() };
    let mut body = ctx.fixtures.json("media/images-request.json")?;
    tokio::task::spawn_blocking(move || {
        let expected = measured(index, &bytes)?;
        let &Guard(_, actual, maximum) = expected.last().ok_or(INPUT)?;
        if maximum != number(&case, "maximum")? || actual <= maximum
            || (index == 5 && hex(&bytes) != text(&case, "/rawSha256")?)
        {
            return Err(INPUT);
        }
        let kind = if index < 7 { "png" } else { "jpeg" };
        let mut url = format!("data:image/{kind};base64,");
        STANDARD.encode_string(bytes, &mut url);
        let parts = body.pointer_mut("/messages/0/content").and_then(Value::as_array_mut).ok_or(INPUT)?;
        parts.truncate(1);
        parts.push(json!({"type":"image_url", "image_url":{"url":url}}));
        Input::encode(body, text(&case, "/reason")?, expected)
    }).await.map_err(|_| INPUT)?
}

// No expansion beyond the reviewed byte count, even for a bad archive.
// A read/write interrupted by timeout is abandoned with both pipes. The
// process owner always waits for exit before returning from this scope.
async fn unpack(source: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("/usr/bin/gzip").arg("-dc").env_clear()
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .kill_on_drop(true).spawn().map_err(|_| INPUT)?;
    let operation = async {
        let mut input = child.stdin.take().ok_or(INPUT)?;
        let mut output = child.stdout.take().ok_or(INPUT)?.take(EXPANDED as u64);
        let mut bytes = Vec::with_capacity(EXPANDED);
        let write = async {
            let result = input.write_all(source).await;
            drop(input);
            result
        };
        tokio::try_join!(write, output.read_to_end(&mut bytes)).map_err(|_| INPUT)?;
        drop(output);
        if !child.wait().await.map_err(|_| INPUT)?.success() || bytes.len() != EXPANDED {
            return Err(INPUT);
        }
        Ok(bytes)
    };
    match tokio::time::timeout(Duration::from_secs(15), operation).await {
        Ok(Ok(bytes)) => Ok(bytes),
        _ => {
            if !matches!(child.try_wait(), Ok(Some(_))) {
                child.kill().await.map_err(|_| Fault::Blocked("media gzip reap unavailable"))?;
            }
            Err(INPUT)
        }
    }
}

fn measured(index: usize, bytes: &[u8]) -> Result<Vec<Guard>> {
    if index != 5 && bytes.len() > FILE_CAP {
        return Err(INPUT);
    }
    let (width, height, scans) = if index < 7 {
        let rest = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR").ok_or(INPUT)?;
        let (w, rest) = rest.split_first_chunk::<4>().ok_or(INPUT)?;
        let h = rest.first_chunk::<4>().ok_or(INPUT)?;
        (u64::from(u32::from_be_bytes(*w)), u64::from(u32::from_be_bytes(*h)), 0)
    } else {
        jpeg(bytes)?
    };
    let safe = match (index, width, height, scans) {
        (4, 201, 1, 0) | (6, 8192, 4097, 0) | (7, 8192, 8193, 1) | (9, 8192, 8192, 51) => true,
        (5, 256, 256, 0) => bytes.len() == EXPANDED,
        (8, 256, 256, 101) => bytes.len() <= 1 << 20,
        _ => false,
    };
    if !safe {
        return Err(INPUT);
    }
    guards::expected(bytes.len() as u64, width, height, scans)
}

pub(super) fn jpeg(bytes: &[u8]) -> Result<(u64, u64, u64)> {
    let mut tail = bytes.strip_prefix(&[0xff, 0xd8]).ok_or(INPUT)?;
    let mut frame = None;
    let mut scans = 0_u64;
    let mut entropy = false;
    while !tail.is_empty() {
        if entropy {
            let marker = tail.iter().position(|&b| b == 0xff).ok_or(INPUT)?;
            tail = tail.get(marker..).ok_or(INPUT)?;
        }
        tail = tail.strip_prefix(&[0xff]).ok_or(INPUT)?;
        while let Some(rest) = tail.strip_prefix(&[0xff]) {
            tail = rest;
        }
        let (&code, rest) = tail.split_first().ok_or(INPUT)?;
        if entropy && matches!(code, 0x00 | 0xd0..=0xd7) {
            tail = rest;
            continue;
        }
        if code == 0xd9 && rest.is_empty() && scans > 0 {
            let (width, height) = frame.ok_or(INPUT)?;
            return Ok((width, height, scans));
        }
        let length = usize::from(u16::from_be_bytes(*rest.first_chunk::<2>().ok_or(INPUT)?));
        let data = rest.get(2..length).ok_or(INPUT)?;
        tail = rest.get(length..).ok_or(INPUT)?;
        entropy = false;
        match code {
            0xc0..=0xc2 if frame.is_none() => {
                let [8, a, b, c, d, components, table @ ..] = data else { return Err(INPUT) };
                if *components == 0 || table.len() != usize::from(*components) * 3 {
                    return Err(INPUT);
                }
                frame = Some((u64::from(u16::from_be_bytes([*c, *d])),
                    u64::from(u16::from_be_bytes([*a, *b]))));
            }
            0xda if frame.is_some() => {
                let (&components, rest) = data.split_first().ok_or(INPUT)?;
                if components == 0 || rest.len() != usize::from(components) * 2 + 3 {
                    return Err(INPUT);
                }
                scans += 1;
                entropy = true;
            }
            0xc4 | 0xdb | 0xdd | 0xe0..=0xef | 0xfe => {}
            _ => return Err(INPUT),
        }
    }
    Err(INPUT)
}
