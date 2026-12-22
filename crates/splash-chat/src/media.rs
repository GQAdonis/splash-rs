//! Inline image preparation for the installed Qwen4 processor. The template
//! sees one image part per source and the engine sees a run of merged tokens.

use std::fmt;
use std::path::Path;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use crate::prompt_tokenizer::{PromptTokenizer, to_u32};
use crate::{ChatError, ChatMessage, ContentPart, ModelFiles, ValidatedConversation};

mod raster;

const PAD: u32 = 248056;
const PATCH: u32 = 16;
const MERGE: u32 = 2;
const MIN_PIXELS: u32 = 65_536;
const MAX_PIXELS: u32 = 4_194_304;
const MAX_IMAGE_BYTES: usize = 32 * 1024 * 1024;
const MAX_SPANS: usize = 1024;

/// A page from the confined document worker. The text includes the worker's
/// page label and line breaks. The raster is a PNG data URL.
pub struct DocumentPage {
    /// Extracted, framed page text.
    pub text: String,
    /// Full-page raster, including vector drawings.
    pub image_url: String,
}

impl DocumentPage {
    /// Replace a PDF part with its pages in source order, text before raster.
    #[must_use]
    pub fn into_parts(self) -> [ContentPart; 2] {
        [ContentPart::Text(self.text), ContentPart::Image(self.image_url)]
    }
}

/// One full-grid image. The span and the backing RGB bytes travel together
/// until the caller transfers ownership to the engine request.
pub struct PreparedImage {
    /// First merged placeholder in the expanded prompt.
    pub offset: u32,
    /// Number of merged placeholders.
    pub tokens: u32,
    /// Upright height in 16-pixel patches.
    pub grid_height: u32,
    /// Upright width in 16-pixel patches.
    pub grid_width: u32,
    /// First eight digest bytes as a little-endian integer.
    pub digest_lo: u64,
    /// Next eight digest bytes as a little-endian integer.
    pub digest_hi: u64,
    /// Tight, top-down RGB8. Never log or persist this buffer.
    pub pixels: Vec<u8>,
}

impl fmt::Debug for PreparedImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedImage")
            .field("offset", &self.offset)
            .field("tokens", &self.tokens)
            .field("bytes", &self.pixels.len())
            .finish_non_exhaustive()
    }
}

/// Guard that prevented an image from reaching raster decoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageLimit {
    /// Encoded data, including the allowance for wrapped lines.
    EncodedBytes,
    /// Decoded source file bytes.
    SourceBytes,
    /// Longer dimension compared with 200 times the shorter one.
    Aspect,
    /// Source width times height, before orientation or scaling.
    SourcePixels,
    /// Number of JPEG start-of-scan markers.
    JpegScans,
    /// Number of scans times source pixels.
    JpegWork,
}

/// Synchronous observations from the actual guard and decoder call sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaEvent {
    /// Invalid PDF base64 rejected before starting a worker.
    InvalidPdfEncoding,
    /// Actual Xberg page count and remaining request budget in the worker.
    PageCount { pid: u32, actual: usize, maximum: usize, rejected: bool },
    /// One-based page entering Xberg extraction in the worker.
    PageText { pid: u32, page: usize },
    /// One-based page entering Xberg full-page rendering in the worker.
    PageRaster { pid: u32, page: usize },
    /// Compare these operands in order, including successful guards before
    /// a rejection. For JPEG work the two prior quantities are scans and pixels.
    Guard { index: usize, limit: ImageLimit, actual: u64, maximum: u64 },
    /// Rejection before starting any raster decode for this span.
    Rejected {
        /// Zero-based image index.
        index: usize,
        /// Limit enforced.
        limit: ImageLimit,
        /// Measured quantity.
        actual: u64,
        /// Largest permitted quantity in the same units.
        maximum: u64,
    },
    /// All source guards passed and the next operation is raster decode.
    Raster {
        /// Zero-based image index.
        index: usize,
        /// Stored source width.
        width: u32,
        /// Stored source height.
        height: u32,
        /// Zero for formats other than JPEG.
        scans: u64,
    },
    /// Entry to pixel resampling with the target width and height.
    Resize { index: usize, width: u32, height: u32 },
}

/// Request-local limits and hooks used on the blocking preparation worker.
/// Pass the live engine's vision flag and context size when serving.
pub struct MediaOptions<'a> {
    /// Whether vision is enabled for this engine.
    pub vision: bool,
    /// Context size, reserving at least one output token.
    pub max_context: u32,
    /// Serving cap in prepared pixels per image.
    pub max_image_pixels: u32,
    /// True if cancelled or past the request deadline.
    pub cancelled: &'a dyn Fn() -> bool,
    /// Optional in-memory measurements, with no media content.
    pub observe: Option<&'a mut dyn FnMut(MediaEvent)>,
}

impl Default for MediaOptions<'_> {
    fn default() -> Self {
        Self {
            vision: true,
            max_context: 128 * 1024,
            max_image_pixels: MAX_PIXELS,
            cancelled: &|| false,
            observe: None,
        }
    }
}

impl MediaOptions<'_> {
    fn check_time(&self) -> Result<(), ChatError> {
        if (self.cancelled)() {
            return Err(ChatError::MediaCancelled);
        }
        Ok(())
    }

    fn emit(&mut self, event: MediaEvent) {
        if let Some(observe) = &mut self.observe {
            observe(event);
        }
    }

    fn guard(
        &mut self,
        index: usize,
        limit: ImageLimit,
        actual: u64,
        maximum: u64,
        error: ChatError,
    ) -> Result<(), ChatError> {
        self.emit(MediaEvent::Guard { index, limit, actual, maximum });
        if actual > maximum {
            self.emit(MediaEvent::Rejected { index, limit, actual, maximum });
            return Err(error);
        }
        Ok(())
    }
}

// The installed model carries the vision configuration, while its separate
// preprocessor file stays in the source snapshot. Bind the same geometry to
// both the installed tower and its tokenizer. Text-only installations still load.
pub(crate) fn supports_vision(dir: &Path, tokenizer: &PromptTokenizer) -> bool {
    let Some(config) = std::fs::read_to_string(dir.join("config.json"))
        .ok()
        .and_then(|json| serde_json::from_str::<Value>(&json).ok())
    else {
        return false;
    };
    let Some(tower) = config.get("vision_config") else {
        return false;
    };
    config.get("image_token_id").and_then(Value::as_u64) == Some(u64::from(PAD))
        && tower.get("patch_size").and_then(Value::as_u64) == Some(u64::from(PATCH))
        && tower.get("spatial_merge_size").and_then(Value::as_u64) == Some(u64::from(MERGE))
        && tower.get("temporal_patch_size").and_then(Value::as_u64) == Some(2)
        && tower.get("in_channels").and_then(Value::as_u64) == Some(3)
        && tokenizer.tokens("<|image_pad|>").is_ok_and(|ids| ids == [PAD])
}

fn invalid(reason: &'static str) -> ChatError {
    ChatError::InvalidMessages { reason }
}

fn unprocessable() -> ChatError {
    invalid("Could not process image")
}

pub(crate) fn prepare(
    model: &ModelFiles,
    input: &ValidatedConversation<'_>,
    options: &mut MediaOptions<'_>,
) -> Result<Vec<PreparedImage>, ChatError> {
    let mut urls = Vec::new();
    for message in input.messages() {
        let (ChatMessage::User(parts) | ChatMessage::Tool { content: parts, .. }) = message else {
            continue;
        };
        for part in parts {
            match part {
                ContentPart::Text(_) => continue,
                ContentPart::Pdf(_) => return Err(ChatError::DocumentUnavailable),
                ContentPart::Image(url) => {
                    if !options.vision || !model.supports_vision() {
                        return Err(invalid(
                            "image input is not supported: this model is serving without vision",
                        ));
                    }
                    if urls.len() == MAX_SPANS {
                        return Err(invalid("requests support at most 1024 images"));
                    }
                    urls.push(url.as_str());
                }
            }
        }
    }
    let mut images = Vec::with_capacity(urls.len());
    let mut tokens = 0;
    for (index, url) in urls.into_iter().enumerate() {
        options.check_time()?;
        let bytes = data_url(url, index, options)?;
        let image = raster::prepare(&bytes, index, tokens, options)?;
        options.check_time()?;
        tokens += image.tokens;
        images.push(image);
    }
    Ok(images)
}

fn data_url(url: &str, index: usize, options: &mut MediaOptions<'_>) -> Result<Vec<u8>, ChatError> {
    let url = url
        .strip_prefix("data:")
        .ok_or_else(|| invalid("only data: image URLs are supported"))?;
    let (header, encoded) = url.split_once(',').unwrap_or((url, ""));
    if !header.contains(";base64") {
        return Err(invalid("image data URLs must be base64-encoded"));
    }
    const CHARACTERS: usize = 4 * MAX_IMAGE_BYTES.div_ceil(3);
    const WRAPPED: usize = CHARACTERS + 2 * CHARACTERS.div_ceil(76);
    let too_large = || invalid("image exceeds the size limit");
    options.guard(
        index,
        ImageLimit::EncodedBytes,
        encoded.len() as u64,
        WRAPPED as u64,
        too_large(),
    )?;

    // Accept wrapped, standard or URL-safe base64, with or without padding.
    let mut normalized = Vec::with_capacity(encoded.len() + 3);
    for byte in encoded.bytes() {
        normalized.push(match byte {
            b' ' | b'\t' | b'\r' | b'\n' => continue,
            b'-' => b'+',
            b'_' => b'/',
            other => other,
        });
    }
    normalized.resize(normalized.len().next_multiple_of(4), b'=');
    let padding = normalized
        .iter()
        .rev()
        .take(2)
        .take_while(|&&b| b == b'=')
        .count();
    let size = normalized.len() / 4 * 3 - padding;
    options.guard(
        index,
        ImageLimit::SourceBytes,
        size as u64,
        MAX_IMAGE_BYTES as u64,
        too_large(),
    )?;
    STANDARD
        .decode(normalized)
        .map_err(|_| invalid("image data URL is not valid base64"))
}

/// Count the actual control tokens, never the strings in user text. A literal
/// pad in a message must neither consume a span nor shift a later offset.
pub(crate) fn expand(
    tokens: &mut Vec<u32>,
    images: &mut [PreparedImage],
    max_context: u32,
) -> Result<(), ChatError> {
    if images.is_empty() {
        return Ok(());
    }
    let mismatch = || invalid("image count does not match the rendered template");
    if tokens.iter().filter(|&&id| id == PAD).count() != images.len() {
        return Err(mismatch());
    }
    let count = tokens.len() - images.len() + images.iter().map(|i| i.tokens as usize).sum::<usize>();
    if count >= max_context as usize {
        return Err(ChatError::ContextLength {
            prompt_tokens: to_u32(count),
            limit: max_context.saturating_sub(1),
        });
    }
    let mut expanded = Vec::with_capacity(count);
    let mut spans = images.iter_mut();
    for &token in tokens.iter() {
        if token == PAD {
            let image = spans.next().ok_or_else(mismatch)?;
            image.offset = to_u32(expanded.len());
            expanded.extend(std::iter::repeat_n(PAD, image.tokens as usize));
        } else {
            expanded.push(token);
        }
    }
    *tokens = expanded;
    Ok(())
}
