//! Header checks precede raster allocation. No path or URL is passed to a codec.

use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbImage, imageops};
use sha2::{Digest, Sha256};

use super::{
    ImageLimit, MAX_PIXELS, MERGE, MIN_PIXELS, MediaEvent, MediaOptions, PATCH, PreparedImage,
    invalid, unprocessable,
};
use crate::ChatError;

const MAX_SOURCE: u64 = 32 * 1024 * 1024;
const MAX_JPEG_SOURCE: u64 = 2 * MAX_SOURCE;
const MAX_SCANS: u64 = 100;
const FACTOR: u32 = PATCH * MERGE;

pub(super) fn prepare(
    bytes: &[u8],
    index: usize,
    previous_tokens: u32,
    options: &mut MediaOptions<'_>,
) -> Result<PreparedImage, ChatError> {
    let format = image::guess_format(bytes).map_err(|_| unprocessable())?;
    let codec = match format {
        ImageFormat::Jpeg => "JPEG",
        ImageFormat::Png => "PNG",
        ImageFormat::WebP => "WEBP",
        ImageFormat::Gif => "GIF",
        _ => return Err(unprocessable()),
    };
    let jpeg = format == ImageFormat::Jpeg;
    let scans = if jpeg { jpeg_scans(bytes)? } else { 0 };
    options.guard(index, ImageLimit::JpegScans, scans, MAX_SCANS, unprocessable())?;

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    if format == ImageFormat::Gif {
        // An inner frame can declare a larger buffer than the logical canvas.
        let mut limits = Limits::default();
        limits.max_alloc = Some(4 * MAX_SOURCE);
        reader.limits(limits);
    }
    let mut decoder = reader.into_decoder().map_err(|_| unprocessable())?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 {
        return Err(invalid("image dimensions must be positive"));
    }
    let pixels = u64::from(width) * u64::from(height);
    let limit = if jpeg { MAX_JPEG_SOURCE } else { MAX_SOURCE };
    options.guard(
        index,
        ImageLimit::SourcePixels,
        pixels,
        limit,
        ChatError::SourcePixels {
            pixels,
            limit,
            codec,
            suffix: if jpeg { "" } else { ", 67108864 for a JPEG" },
        },
    )?;
    // Both factors are bounded individually before this multiplication.
    options.guard(
        index,
        ImageLimit::JpegWork,
        pixels * scans,
        MAX_SCANS * MAX_SOURCE,
        unprocessable(),
    )?;
    options.guard(
        index,
        ImageLimit::Aspect,
        u64::from(width.max(height)),
        200 * u64::from(width.min(height)),
        invalid("absolute aspect ratio must be at most 200"),
    )?;
    let (mut w, mut h) = smart_resize(width, height, options.max_image_pixels)?;
    let tokens = (w / FACTOR) * (h / FACTOR);
    if previous_tokens + tokens >= options.max_context {
        return Err(ChatError::ContextLength {
            prompt_tokens: previous_tokens + tokens,
            limit: options.max_context.saturating_sub(1),
        });
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    options.check_time()?;
    options.emit(MediaEvent::Raster { index, width, height, scans });
    let mut decoded = DynamicImage::from_decoder(decoder).map_err(|_| unprocessable())?;
    options.check_time()?;
    decoded.apply_orientation(orientation);
    if decoded.width() != width {
        std::mem::swap(&mut w, &mut h);
    }
    let rgb = on_white(decoded)?;
    let prepared = if rgb.dimensions() == (w, h) {
        rgb
    } else {
        options.emit(MediaEvent::Resize { index, width: w, height: h });
        imageops::resize(&rgb, w, h, imageops::FilterType::CatmullRom)
    };
    options.check_time()?;
    let pixels = prepared.into_raw();
    let grid_height = h / PATCH;
    let grid_width = w / PATCH;
    let (digest_lo, digest_hi) = digest(grid_height, grid_width, &pixels)?;
    Ok(PreparedImage {
        offset: 0,
        tokens,
        grid_height,
        grid_width,
        digest_lo,
        digest_hi,
        pixels,
    })
}

// Count SOS markers only within the first JPEG. Length-delimited payloads
// can contain nested JPEGs, while stuffed FF 00 and restart markers in scan
// data have no length. Skip them as in server/images.py::_jpeg_scans.
fn jpeg_scans(bytes: &[u8]) -> Result<u64, ChatError> {
    let mut rest = bytes.strip_prefix(&[0xff, 0xd8]).ok_or_else(unprocessable)?;
    let mut scans = 0;
    while let Some(pos) = rest.windows(2).position(|pair| {
        matches!(pair, [0xff, 0xc0..=0xcf | 0xd9..=0xfe])
    }) {
        let Some([_, code, segment @ ..]) = rest.get(pos..) else {
            return Err(unprocessable());
        };
        if *code == 0xd9 {
            break;
        }
        if *code == 0xda {
            scans += 1;
        }
        let Some(length) = segment.first_chunk::<2>() else {
            return Err(unprocessable());
        };
        let length = usize::from(u16::from_be_bytes(*length));
        if length < 2 {
            return Err(unprocessable());
        }
        rest = segment.get(length..).ok_or_else(unprocessable)?;
    }
    Ok(scans)
}

// As in Qwen smart_resize, align to whole merged tokens before comparing
// against the budget. Upscaling can overshoot a small configured maximum.
fn smart_resize(width: u32, height: u32, cap: u32) -> Result<(u32, u32), ChatError> {
    if !(MIN_PIXELS..=MAX_PIXELS).contains(&cap) {
        return Err(invalid("invalid image pixel budget"));
    }
    let width = f64::from(width);
    let height = f64::from(height);
    let unit = f64::from(FACTOR);
    let mut w = (width / unit).round_ties_even() as u32 * FACTOR;
    let mut h = (height / unit).round_ties_even() as u32 * FACTOR;
    if w * h > cap {
        let scale = (height * width / f64::from(cap)).sqrt();
        w = ((width / scale / unit).floor() as u32).max(1) * FACTOR;
        h = ((height / scale / unit).floor() as u32).max(1) * FACTOR;
    } else if w * h < MIN_PIXELS {
        let scale = (f64::from(MIN_PIXELS) / (height * width)).sqrt();
        w = (width * scale / unit).ceil() as u32 * FACTOR;
        h = (height * scale / unit).ceil() as u32 * FACTOR;
    }
    while w * h > cap {
        if h >= w && h > FACTOR {
            h -= FACTOR;
        } else {
            w -= FACTOR;
        }
    }
    Ok((w, h))
}

fn on_white(decoded: DynamicImage) -> Result<RgbImage, ChatError> {
    if !decoded.has_alpha() {
        return Ok(decoded.into_rgb8());
    }
    let rgba = decoded.into_rgba8();
    let (width, height) = rgba.dimensions();
    let data = rgba.into_raw();
    let mut rgb = Vec::with_capacity(data.len() / 4 * 3);
    for &[red, green, blue, alpha] in data.as_chunks::<4>().0 {
        let a = u32::from(alpha);
        rgb.extend([red, green, blue].map(|channel| {
            ((u32::from(channel) * a + 255 * (255 - a) + 127) / 255) as u8
        }));
    }
    RgbImage::from_raw(width, height, rgb).ok_or_else(unprocessable)
}

fn digest(height: u32, width: u32, pixels: &[u8]) -> Result<(u64, u64), ChatError> {
    let mut hash = Sha256::new();
    hash.update(height.to_le_bytes());
    hash.update(width.to_le_bytes());
    hash.update(pixels);
    let bytes: [u8; 32] = hash.finalize().into();
    let [lo, hi, ..] = bytes.as_chunks::<8>().0 else {
        return Err(unprocessable());
    };
    Ok((u64::from_le_bytes(*lo), u64::from_le_bytes(*hi)))
}
