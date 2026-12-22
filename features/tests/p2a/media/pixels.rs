//! Independent reference canvases, prompt and v20 pixel payload layout.
//! All byte comparisons happen before the receipt is constructed.
use image::ImageFormat;
use serde_json::{Value, json};
use splash_core::FrameType;

use super::guards::{self, Source};

use super::super::fixtures::hex;
use super::super::observe::Image;
use super::super::schema::cohort_tokens::TokenTable;
use super::{Checks, Context, DELIVERY, Fault, INPUT, RECORD, Request, Result, flag, number, text};

const BAD: Fault = Fault::Fail("invalid media association");
const PAD: u32 = 248056;

pub(in crate::p2a) struct Reference {
    document: bool,
    question: String,
    expected: Vec<Value>,
    pages: Vec<Vec<u8>>,
    sources: Vec<Source>,
}

impl Reference {
    pub(in crate::p2a) fn load(ctx: &Context, name: &str, document: bool) -> Result<Self> {
        let input = ctx.fixtures.json(name)?;
        let question = text(&input, "/messages/0/content/0/text")?.to_owned();
        let path = if document { "/document/expected" } else { "/images/expected" };
        let index = ctx.fixtures.json("media/index.json")?;
        let expected = index.pointer(path).and_then(Value::as_array).ok_or(INPUT)?.clone();
        let mut pages = Vec::new();
        if document {
            for page in &expected {
                let file = text(page, "/referenceRaster")?;
                pages.push(ctx.fixtures.bytes(&format!("media/{file}"))?.to_vec());
            }
        }
        let sources = expected.iter().map(|page| Source::load(ctx, page, document))
            .collect::<Result<_>>()?;
        Ok(Self { document, question, expected, pages, sources })
    }

    // The pinned Qwen4 template concatenates parts with no separator.
    // Independently reconstruct both the template and expanded token text.
    fn prompt(&self, expand: bool) -> Result<String> {
        let mut prompt = format!(
            "<|im_start|>system\nReasoning effort is set to high.<|im_end|>\n<|im_start|>user\n{}",
            self.question
        );
        for page in &self.expected {
            if self.document {
                prompt.push_str(text(page, "/textBeforeImage")?);
            }
            prompt.push_str("<|vision_start|>");
            let count = if expand { number(page, "mergedTokens")? } else { 1 };
            for _ in 0..count {
                prompt.push_str("<|image_pad|>");
            }
            prompt.push_str("<|vision_end|>");
        }
        prompt.push_str("<|im_end|>\n<|im_start|>assistant\n<think>");
        Ok(prompt)
    }

    pub(in crate::p2a) fn measure(
        &self, request: &Request, answer: &Value, table: &TokenTable,
        dispatches: usize, effective: [u8; 32],
    ) -> Result<Value> {
        let [render] = request.renders.as_slice() else { return Err(BAD) };
        let sent = request.sent()?;
        let start = request.start()?;
        let done = request.done()?;
        let cold = guards::cold(request, self.document, &self.sources)?;
        let rasters = &cold.rasters;
        let mut spans = Vec::new();
        for (index, expected) in self.expected.iter().enumerate() {
            let image = render.images.get(index).ok_or(BAD)?;
            let span = sent.image_spans.get(index).ok_or(BAD)?;
            let (at, wh) = rasters.get(index).ok_or(RECORD)?;
            let rgb = if self.document {
                let page = self.pages.get(index).ok_or(INPUT)?;
                let rgb = image::load_from_memory_with_format(page, ImageFormat::Png)
                    .map_err(|_| INPUT)?.into_rgb8();
                if rgb.dimensions() != (384, 288) || hex(rgb.as_raw()) != text(expected, "/rgbSha256")? {
                    return Err(INPUT);
                }
                rgb.as_raw() == &image.pixels
            } else {
                canvas(index, image)
            };
            let mut grid = Vec::with_capacity(8 + image.pixels.len());
            grid.extend_from_slice(&image.grid_height.to_le_bytes());
            grid.extend_from_slice(&image.grid_width.to_le_bytes());
            grid.extend_from_slice(&image.pixels);
            let digest = |key| -> Result<u64> {
                let raw = text(expected, key)?.strip_prefix("0x").ok_or(INPUT)?;
                u64::from_str_radix(raw, 16).map_err(|_| INPUT)
            };
            let offset = span.offset as usize;
            let end = offset.checked_add(span.tokens as usize).ok_or(BAD)?;
            let prompt = &sent.prompt_tokens;
            let pads = prompt.get(offset..end).is_some_and(|p| p.iter().all(|&id| id == PAD))
                && prompt.get(end) != Some(&PAD)
                && offset.checked_sub(1).and_then(|p| prompt.get(p)) != Some(&PAD);
            let size = json!([image.grid_width * 16, image.grid_height * 16]);
            let geometry = *at == index && expected.get("decodedWH") == Some(wh)
                && expected.get("uprightPreparedWH") == Some(&size)
                && expected.get("gridHW") == Some(&json!([image.grid_height, image.grid_width]))
                && number(expected, "mergedTokens")? == u64::from(image.tokens)
                && number(expected, "rgbBytes")? == image.pixels.len() as u64;
            let identity = image.digest_lo == digest("/digestLo")?
                && image.digest_hi == digest("/digestHi")?
                && hex(&grid) == text(expected, "/gridRgbSha256")?
                && hex(&image.pixels) == text(expected, "/rgbSha256")?;
            let sent_matches = span.grid_height == image.grid_height && span.grid_width == image.grid_width
                && span.content_height == 0 && span.content_width == 0
                && span.digest_lo == image.digest_lo && span.digest_hi == image.digest_hi
                && span.offset == image.offset && span.tokens == image.tokens;
            spans.push(json!({
                "index":index, "width":image.grid_width * 16, "height":image.grid_height * 16,
                "offset":offset, "tokens":span.tokens, "bytes":image.pixels.len(),
                "geometry":geometry, "rgb":rgb, "identity":identity, "span":sent_matches && pads,
            }));
        }
        let (pulls, replies) = delivery(request, &render.images)?;
        let count = self.expected.len();
        let content = answer.pointer("/choices/0/message/content").and_then(Value::as_str).ok_or(BAD)?;
        let finished = answer.pointer("/choices/0/finish_reason").and_then(Value::as_str) == Some("stop")
            && done.reason == 0 && !done.bounded && done.completion_tokens > 0;
        let prompt = render.text == self.prompt(false)? && render.prompt.tokens == sent.prompt_tokens
            && table.raw(&sent.prompt_tokens)? == self.prompt(true)?.as_bytes()
            && done.prompt_tokens as usize == sent.prompt_tokens.len();
        Ok(json!({
            "effective_sha256":effective, "dispatches":dispatches,
            "matched":start.matched_prompt_tokens, "finished":finished, "prompt":prompt,
            "facts":facts(content,self.document),
            "worker_pid":cold.worker, "pages":if self.document { 2 } else { 0 },
            "raster_entries":rasters.len(), "resize_entries":cold.resized, "guards":cold.guards,
            "count":rasters.len() == count && render.images.len() == count && sent.image_spans.len() == count,
            "spans":spans, "pulls":pulls, "replies":replies,
        }))
    }
}

// Synthetic drawings follow media/index.json, independently of decoder,
// orientation, alpha blending and resizing code in the candidate.
fn canvas(index: usize, image: &Image) -> bool {
    let width = if index == 0 { 224 } else { 256 };
    image.pixels.chunks_exact(3).enumerate().all(|(n, rgb)| {
        let x = n % width;
        let y = n / width;
        let broad = 32..224;
        let narrow = 96..160;
        let expected = match index {
            0 if y < 96 => [0, 0, 0],
            1 if broad.contains(&x) && (32..112).contains(&y) => [0, 255, 0],
            1 if broad.contains(&x) && (144..224).contains(&y) => [255, 127, 127],
            0 | 1 => [255; 3],
            2 if (narrow.contains(&x) && broad.contains(&y))
                || (narrow.contains(&y) && broad.contains(&x)) => [0; 3],
            2 => [255, 255, 0],
            3 => [255, 0, 255],
            _ => return false,
        };
        rgb == expected
    })
}

// The completed pipe write contains the 8-byte request ID, a little-endian
// span index, then raw RGB. A pull has the same ID followed by count and IDs.
fn delivery(request: &Request, images: &[Image]) -> Result<(Vec<u32>, Vec<Value>)> {
    let mut pulls = Vec::new();
    let mut replies = Vec::new();
    for frame in &request.frames {
        if !matches!(frame.kind, FrameType::PixelsRequest | FrameType::ImagePixels) {
            continue;
        }
        let payload = frame.payload()?.get(8..).ok_or(BAD)?;
        let (word, rest) = payload.split_first_chunk::<4>().ok_or(BAD)?;
        let field = u32::from_le_bytes(*word);
        if frame.kind == FrameType::PixelsRequest {
            let (words, tail) = rest.as_chunks::<4>();
            if !tail.is_empty() || words.is_empty() || words.len() != field as usize {
                return Err(BAD);
            }
            pulls.extend(words.iter().copied().map(u32::from_le_bytes));
        } else {
            let expected = images.get(field as usize).ok_or(BAD)?;
            replies.push(json!({
                "index":field, "bytes":rest.len(), "rgb":rest == expected.pixels.as_slice(),
                "requested":pulls.get(replies.len()) == Some(&field),
            }));
        }
    }
    Ok((pulls, replies))
}

pub(in crate::p2a) fn compare(row: &Value, count: usize, checks: &mut Checks) -> Result<()> {
    checks.require(number(row, "dispatches")? == 1 && number(row, "matched")? == 0,
        "media request was not cold")?;
    let stages = row.get("guards").and_then(Value::as_array).ok_or(RECORD)?;
    checks.require(stages.len() == count && stages.iter().all(|group| {
        group.as_array().is_some_and(|entries| entries.len() == 6)
    }) && number(row, "raster_entries")? == count as u64
        && number(row, "resize_entries")? == u64::from(count == 4)
        && number(row, "pages")? == if count == 2 { 2 } else { 0 },
        "cold media guard and raster sequence")?;
    checks.require(flag(row, "count") && flag(row, "prompt"), "page text or placeholders changed")?;
    checks.require(flag(row, "finished") && flag(row, "facts"), "missing ordered visual facts")?;
    let spans = row.get("spans").and_then(Value::as_array).ok_or(RECORD)?;
    let pulls = row.get("pulls").and_then(Value::as_array).ok_or(RECORD)?;
    let replies = row.get("replies").and_then(Value::as_array).ok_or(RECORD)?;
    checks.require(spans.len() == count && spans.iter().all(|span| {
        ["geometry","rgb","identity","span"].iter().all(|key| flag(span, key))
    }), "incorrect media geometry or RGB identity")?;
    checks.require(pulls.len() == count && replies.len() == count
        && spans.iter().zip(pulls).zip(replies).enumerate().all(|(i, ((span, pull), reply))| {
            pull.as_u64() == Some(i as u64) && reply.get("index") == Some(pull)
                && flag(reply, "requested") && flag(reply, "rgb")
                && reply.get("bytes") == span.get("bytes")
                && reply.get("bytes").and_then(Value::as_u64).is_some_and(|bytes| bytes > 0)
        }), DELIVERY)
}

// Match words in local groups, allowing synonyms and number words. Never
// grade hidden reasoning, tool output or terms aggregated across pages.
fn facts(content: &str, document: bool) -> bool {
    let normalized = content.to_ascii_lowercase().replace('+', " plus ");
    let words: Vec<_> = normalized.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty()).collect();
    if words.iter().any(|word| matches!(*word, "no" | "not" | "without" | "neither" | "instead")) {
        return false;
    }
    if document {
        let mut headings = words.windows(2).enumerate().filter_map(|(i, pair)| {
            matches!(pair, ["orchard", "37"] | ["harbour" | "harbor", "82"]).then_some(i)
        });
        let (Some(first), Some(second), None) = (headings.next(), headings.next(), headings.next())
            else { return false };
        let a = &words[first..second];
        let b = &words[second..];
        a.first() == Some(&"orchard")
            && matches!(b.first().copied(), Some("harbour" | "harbor"))
            && group(a, &["3|three", "red", "square|squares"])
            && group(b, &["2|two", "blue", "circle|circles|discs|disks"])
            && !group(a, &["blue|circle|circles|discs|disks"])
            && !group(b, &["red|square|squares"])
    } else {
        let groups: &[&[&str]] = &[
            &["black|dark", "band|stripe|strip|bar|rectangle|section", "top|upper",
                "white", "portrait|vertical|upright|tall|taller"],
            &["green", "bar|bars|rectangle|rectangles|stripe|stripes|band|bands", "pink|salmon|rose",
                "white", "above|over|below|under|upper|top|lower|bottom"],
            &["black|dark", "plus|cross", "yellow"],
            &["magenta|fuchsia", "solid|uniform|plain|filled|entirely|pure"],
        ];
        let mut rest = words.as_slice();
        for (i, &terms) in groups.iter().enumerate() {
            let Some(end) = (1..=rest.len().min(96)).find(|&n| group(&rest[..n], terms)) else {
                return false;
            };
            let part = &rest[..end];
            let crossed = match i {
                0 => group(part, &["bottom|landscape|green|pink|yellow|magenta"]),
                1 => group(part, &["yellow|magenta"]) || !green_above_pink(part),
                2 => group(part, &["magenta|fuchsia"]),
                _ => false,
            };
            if crossed {
                return false;
            }
            rest = &rest[end..];
        }
        true
    }
}

fn group(words: &[&str], terms: &[&str]) -> bool {
    terms.iter().all(|term| term.split('|').any(|alternative| words.contains(&alternative)))
}

fn green_above_pink(words: &[&str]) -> bool {
    let green = words.iter().position(|&word| word == "green");
    let pink = words.iter().position(|&word| matches!(word, "pink" | "salmon" | "rose"));
    let (Some(green), Some(pink)) = (green, pink) else { return false };
    let (first, second, relation, upper, lower) = if green < pink {
        (green, pink, "above|over", "top|upper", "bottom|lower")
    } else {
        (pink, green, "below|under", "bottom|lower", "top|upper")
    };
    let between = &words[first..second];
    group(between, &[relation])
        || group(&words[..first], &[upper])
        || group(between, &[upper]) && !group(&words[..first], &[lower])
        || group(&words[second..], &[lower]) && !group(between, &["below|under|above|over"])
}
