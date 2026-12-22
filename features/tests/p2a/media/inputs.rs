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
use super::{Context, Fault, INPUT, Result, number, text};

const FILE_CAP: usize = 32 * 1024 * 1024;
const EXPANDED: usize = FILE_CAP + 1;

pub(super) struct Input {
    pub body: Vec<u8>,
    pub reason: String,
    pub actual: u64,
    pub maximum: u64,
}

impl Input {
    fn encode(body: Value, reason: &str, actual: u64, maximum: u64) -> Result<Self> {
        let body = serde_json::to_vec(&body).map_err(|_| INPUT)?;
        if body.len() >= 128 << 20 {
            return Err(INPUT);
        }
        Ok(Self { body, reason: reason.into(), actual, maximum })
    }
}

pub(super) async fn prepare(ctx: &Context, index: usize) -> Result<Input> {
    let reference = ctx.fixtures.json("media/index.json")?;
    if index < 4 {
        let mut doc = ctx.fixtures.json("media/document-request.json")?;
        let part = doc.pointer_mut("/messages/0/content/1").ok_or(INPUT)?;
        let (reason, actual, maximum) = match index {
            0 => {
                let encoded = STANDARD.encode(ctx.fixtures.bytes("media/overflow.pdf")?);
                *part.pointer_mut("/file/file_data").ok_or(INPUT)? =
                    json!(format!("data:application/pdf;base64,{encoded}"));
                ("PDF processing exceeded a resource limit", 65, 64)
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
        return Input::encode(doc, reason, actual, maximum);
    }
    let case = reference.pointer("/preDecodeRejections/cases")
        .and_then(|cases| cases.get(index - 3)).ok_or(INPUT)?.clone();
    let path = format!("media/{}", text(&case, "/input")?);
    let source = ctx.fixtures.bytes(&path)?;
    let bytes = if index == 5 { unpack(source).await? } else { source.to_vec() };
    let mut body = ctx.fixtures.json("media/images-request.json")?;
    tokio::task::spawn_blocking(move || {
        let (actual, maximum) = measured(index, &bytes)?;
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
        Input::encode(body, text(&case, "/reason")?, actual, maximum)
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

fn measured(index: usize, bytes: &[u8]) -> Result<(u64, u64)> {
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
    let pixels = width * height;
    match (index, width, height, scans) {
        (4, 201, 1, 0) => Ok((width, 200 * height)),
        (5, 256, 256, 0) => Ok((bytes.len() as u64, FILE_CAP as u64)),
        (6, 8192, 4097, 0) => Ok((pixels, 33_554_432)),
        (7, 8192, 8193, 1) => Ok((pixels, 67_108_864)),
        (8, 256, 256, 101) if bytes.len() <= 1 << 20 => Ok((scans, 100)),
        (9, 8192, 8192, 51) => Ok((scans * pixels, 3_355_443_200)),
        _ => Err(INPUT),
    }
}

fn jpeg(bytes: &[u8]) -> Result<(u64, u64, u64)> {
    let mut tail = bytes.strip_prefix(&[0xff, 0xd8]).ok_or(INPUT)?;
    let mut frame = None;
    let mut scans = 0;
    while let Some(marker) = tail.iter().position(|&byte| byte == 0xff) {
        tail = tail.get(marker..).ok_or(INPUT)?;
        while let Some(next) = tail.strip_prefix(&[0xff]) {
            tail = next;
        }
        let (&code, rest) = tail.split_first().ok_or(INPUT)?;
        tail = rest;
        match code {
            0x00 | 0xd0..=0xd7 => continue,
            0xd9 if tail.is_empty() => {
                let (width, height) = frame.ok_or(INPUT)?;
                return Ok((width, height, scans));
            }
            0xc0 | 0xc2 if frame.is_none() => {
                let [_, _, _, h, low_h, w, low_w] = *tail.first_chunk::<7>().ok_or(INPUT)?;
                frame = Some((u64::from(u16::from_be_bytes([w, low_w])),
                    u64::from(u16::from_be_bytes([h, low_h]))));
            }
            0xda => scans += 1,
            _ => {}
        }
        let size = u16::from_be_bytes(*tail.first_chunk::<2>().ok_or(INPUT)?);
        if size < 2 {
            return Err(INPUT);
        }
        tail = tail.get(usize::from(size)..).ok_or(INPUT)?;
    }
    Err(INPUT)
}
