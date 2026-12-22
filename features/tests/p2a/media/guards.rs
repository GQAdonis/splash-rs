//! Fixture-side measurements. Keep this independent of production codecs,
//! JPEG scanning, limit constants and Xberg's page-count implementation.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use splash_core::{ImageLimit, MediaEvent, Observation};

use super::{Context, Fault, INPUT, RECORD, Request, Result, inputs, text};

const WRONG: Fault = Fault::Fail("media stage order or measurement mismatch");
const BYTES: u64 = 33_554_432;
const CHARS: u64 = 4 * BYTES.div_ceil(3);
const WRAPPED: u64 = CHARS + 2 * CHARS.div_ceil(76);

#[derive(Clone, Copy, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct Guard(pub u8, pub u64, pub u64);

pub(super) fn observed(limit: ImageLimit, actual: u64, maximum: u64) -> Guard {
    Guard(match limit {
        ImageLimit::EncodedBytes => 10,
        ImageLimit::SourceBytes => 6,
        ImageLimit::JpegScans => 8,
        ImageLimit::SourcePixels => 7,
        ImageLimit::JpegWork => 9,
        ImageLimit::Aspect => 5,
    }, actual, maximum)
}

pub(super) fn expected(size: u64, width: u64, height: u64, scans: u64) -> Result<Vec<Guard>> {
    let pixels = width.checked_mul(height).ok_or(INPUT)?;
    let work = pixels.checked_mul(scans).ok_or(INPUT)?;
    let mut guards = Vec::new();
    for guard in [
        Guard(10, 4 * size.div_ceil(3), WRAPPED),
        Guard(6, size, BYTES),
        Guard(8, scans, 100),
        Guard(7, pixels, if scans == 0 { 33_554_432 } else { 67_108_864 }),
        Guard(9, work, 3_355_443_200),
        Guard(5, width.max(height), 200 * width.min(height)),
    ] {
        guards.push(guard);
        if guard.1 > guard.2 {
            break;
        }
    }
    Ok(guards)
}

pub(super) fn events(request: &Request) -> impl Iterator<Item = MediaEvent> + '_ {
    request.core.iter().filter_map(|(_, event)| match event {
        Observation::Media(event) => Some(*event),
        _ => None,
    })
}

pub(super) struct Source {
    size: Option<u64>,
    width: u64,
    height: u64,
    scans: u64,
    resize: Option<(u32, u32)>,
}

impl Source {
    pub fn load(ctx: &Context, page: &Value, document: bool) -> Result<Self> {
        let pair = |key| -> Result<(u64, u64)> {
            let values = page.get(key).and_then(Value::as_array).ok_or(INPUT)?;
            let [w, h] = values.as_slice() else { return Err(INPUT) };
            Ok((w.as_u64().ok_or(INPUT)?, h.as_u64().ok_or(INPUT)?))
        };
        let (width, height) = pair("decodedWH")?;
        let (w, h) = pair("uprightPreparedWH")?;
        let mut result = Self { size: None, width, height, scans: 0, resize: None };
        if !document {
            let file = text(page, "/input")?;
            let bytes = ctx.fixtures.bytes(&format!("media/{file}"))?;
            result.size = Some(bytes.len() as u64);
            if file == "photo.jpg" {
                let (x, y, scans) = inputs::jpeg(bytes)?;
                if (x, y) != (width, height) || scans == 0 || (w, h) != (height, width) {
                    return Err(INPUT);
                }
                result.scans = scans;
            } else if (width, height) != (w, h) {
                result.resize = Some((w.try_into().map_err(|_| INPUT)?, h.try_into().map_err(|_| INPUT)?));
            }
        }
        Ok(result)
    }
}

pub(super) struct Cold {
    pub worker: Option<u32>,
    pub rasters: Vec<(usize, Value)>,
    pub resized: usize,
    pub guards: Vec<Vec<Guard>>,
}

pub(super) fn cold(request: &Request, document: bool, sources: &[Source]) -> Result<Cold> {
    let mut events = events(request).peekable();
    let mut result = Cold { worker: None, rasters: Vec::new(), resized: 0, guards: Vec::new() };
    if document {
        let MediaEvent::PageCount { pid, actual: 2, maximum: 64, rejected: false } =
            events.next().ok_or(RECORD)? else { return Err(WRONG) };
        if pid <= 1 || sources.len() != 2 {
            return Err(WRONG);
        }
        for page in 1..=2 {
            if events.next().ok_or(RECORD)? != (MediaEvent::PageText { pid, page })
                || events.next().ok_or(RECORD)? != (MediaEvent::PageRaster { pid, page })
            {
                return Err(WRONG);
            }
        }
        result.worker = Some(pid);
    }
    for (i, source) in sources.iter().enumerate() {
        let mut guards = Vec::new();
        while let Some(MediaEvent::Guard { index, limit, actual, maximum }) = events.peek().copied() {
            if index != i || actual > maximum {
                return Err(WRONG);
            }
            guards.push(observed(limit, actual, maximum));
            events.next();
        }
        // A worker PNG's compression size can differ from the reviewed canvas.
        // Compare the measured file length to its encoded length and caps.
        let size = source.size.or_else(|| guards.get(1).map(|g| g.1)).ok_or(RECORD)?;
        if size == 0 || size > BYTES || guards.len() != 6
            || guards != expected(size, source.width, source.height, source.scans)?
        {
            return Err(WRONG);
        }
        result.guards.push(guards);
        let MediaEvent::Raster { index, width, height, scans } = events.next().ok_or(RECORD)?
            else { return Err(WRONG) };
        if index != i || (u64::from(width), u64::from(height), scans)
            != (source.width, source.height, source.scans)
        {
            return Err(WRONG);
        }
        result.rasters.push((index, json!([width, height])));
        if let Some((width, height)) = source.resize {
            if events.next().ok_or(RECORD)? != (MediaEvent::Resize { index, width, height }) {
                return Err(WRONG);
            }
            result.resized += 1;
        }
    }
    if events.next().is_some() {
        return Err(WRONG);
    }
    Ok(result)
}
