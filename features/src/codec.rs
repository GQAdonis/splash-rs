//! What the frame codec makes of upstream's golden frames.

use splash_protocol::{ClientFrame, Event, FrameDecoder};

use crate::golden::GoldenFrame;

/// The outcome of decoding one client frame and encoding the result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundTrip {
    /// The encoded bytes equal the reference bytes.
    Equal,
    /// Encoding matched the original and only the injected bit differs.
    Flipped { index: usize },
    /// The encoded bytes differ from the reference bytes.
    Differs {
        /// How many bytes the codec wrote.
        produced: usize,
        /// How many bytes the reference holds.
        expected: usize,
    },
    /// The codec refused to decode or to encode the frame.
    Refused {
        /// The codec's error.
        reason: String,
    },
    /// The fixture holds no client frame of that name.
    Missing,
}

/// One decoded field of an event: its name and its value as text.
pub type Field = (&'static str, String);

/// Decodes a client frame from the fixture's bytes, encodes the result and
/// compares it with the frame's reference bytes.
#[must_use]
pub fn round_trip(frame: &GoldenFrame) -> RoundTrip {
    let mut decoder = FrameDecoder::for_client_frames();
    decoder.feed(&frame.bytes);
    let wire = match decoder.next_frame() {
        Ok(Some(wire)) => wire,
        Ok(None) => {
            return RoundTrip::Refused {
                reason: "the bytes are not one whole frame".to_owned(),
            };
        }
        Err(error) => {
            return RoundTrip::Refused {
                reason: error.to_string(),
            };
        }
    };
    let encoded = ClientFrame::decode(&wire).and_then(|decoded| decoded.encode());
    match encoded {
        Ok(bytes) if bytes == frame.reference => RoundTrip::Equal,
        Ok(bytes) if bytes == frame.bytes && bytes.len() == frame.reference.len() => {
            let mut differences = bytes
                .iter()
                .zip(&frame.reference)
                .enumerate()
                .filter(|(_, (actual, reference))| actual != reference);
            match (differences.next(), differences.next()) {
                (Some((index, (actual, reference))), None) if actual ^ reference == 1 => {
                    RoundTrip::Flipped { index }
                }
                _ => RoundTrip::Differs {
                    produced: bytes.len(),
                    expected: frame.reference.len(),
                },
            }
        }
        Ok(bytes) => RoundTrip::Differs {
            produced: bytes.len(),
            expected: frame.reference.len(),
        },
        Err(error) => RoundTrip::Refused {
            reason: error.to_string(),
        },
    }
}

/// Decodes an engine event from the original fixture bytes and lists its
/// fields. Token lists and messages are given as counts and sizes.
///
/// # Errors
///
/// The codec's error as text, where the bytes do not decode as one event.
pub fn event_fields(frame: &GoldenFrame) -> Result<Vec<Field>, String> {
    let mut decoder = FrameDecoder::for_engine_events();
    decoder.feed(&frame.bytes);
    match decoder.next_event() {
        Ok(Some(event)) => Ok(fields_of(&event)),
        Ok(None) => Err("the bytes are not one whole frame".to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

fn fields_of(event: &Event) -> Vec<Field> {
    match event {
        Event::Ready(ready) => vec![
            ("kind", "ready".to_owned()),
            ("max_concurrent_requests", ready.max_concurrent_requests.to_string()),
            ("max_context_tokens", ready.max_context_tokens.to_string()),
            ("vision", ready.vision.to_string()),
            ("vocabulary_size", ready.vocabulary_size.to_string()),
            ("mask_rows", ready.mask_rows.to_string()),
            ("stop_token_count", ready.stop_tokens.len().to_string()),
        ],
        Event::Warming(warming) => vec![
            ("kind", "warming".to_owned()),
            ("steps_done", warming.steps_done.to_string()),
            ("steps", warming.steps.to_string()),
        ],
        Event::StartFailed(failed) => vec![
            ("kind", "start_failed".to_owned()),
            ("failure_kind", format!("{:?}", failed.kind)),
            ("bound", format!("{:?}", failed.bound)),
            ("required_bytes", failed.required_bytes.to_string()),
            ("budget_bytes", failed.budget_bytes.to_string()),
            ("plan_context_tokens", failed.plan_context_tokens.to_string()),
            ("message_bytes", failed.message.len().to_string()),
        ],
        Event::StatusJson(status) => vec![
            ("kind", "status_json".to_owned()),
            ("correlation_id", status.correlation_id.to_string()),
            ("json_bytes", status.json.len().to_string()),
        ],
        other => request_fields_of(other),
    }
}

fn request_fields_of(event: &Event) -> Vec<Field> {
    match event {
        Event::Start(start) => vec![
            ("kind", "start".to_owned()),
            ("request_id", start.request_id.to_string()),
            ("lane", start.lane.to_string()),
            ("matched_prompt_tokens", start.matched_prompt_tokens.to_string()),
            ("prefix_tokens", start.prefix_tokens.to_string()),
            ("state_source", format!("{:?}", start.state_source)),
            ("lost_state", start.lost_state.to_string()),
            ("reuse_end", format!("{:?}", start.reuse_end)),
            ("reuse_end_tokens", start.reuse_end_tokens.to_string()),
        ],
        Event::PromptProgress(progress) => vec![
            ("kind", "prompt_progress".to_owned()),
            ("request_id", progress.request_id.to_string()),
            ("processed_tokens", progress.processed_tokens.to_string()),
            ("elapsed_micros", progress.elapsed_micros.to_string()),
        ],
        Event::Tokens(tokens) => vec![
            ("kind", "tokens".to_owned()),
            ("request_id", tokens.request_id.to_string()),
            ("sequence_offset", tokens.sequence_offset.to_string()),
            ("token_count", tokens.tokens.len().to_string()),
        ],
        Event::MaskRequest(mask) => vec![
            ("kind", "mask_request".to_owned()),
            ("request_id", mask.request_id.to_string()),
            ("mask_request_id", mask.mask_request_id.to_string()),
            ("words_per_mask", mask.words_per_mask.to_string()),
            ("simulation_token_count", mask.simulation_tokens.len().to_string()),
            ("parent_count", mask.parents.len().to_string()),
        ],
        Event::PixelsRequest(pixels) => vec![
            ("kind", "pixels_request".to_owned()),
            ("request_id", pixels.request_id.to_string()),
            ("span_count", pixels.spans.len().to_string()),
        ],
        other => outcome_fields_of(other),
    }
}

fn outcome_fields_of(event: &Event) -> Vec<Field> {
    match event {
        Event::Done(done) => vec![
            ("kind", "done".to_owned()),
            ("request_id", done.request_id.to_string()),
            ("reason", format!("{:?}", done.reason)),
            ("bounded", done.bounded.to_string()),
            ("prompt_tokens", done.prompt_tokens.to_string()),
            ("completion_tokens", done.completion_tokens.to_string()),
            ("prefill_micros", done.prefill_micros.to_string()),
            ("decode_micros", done.decode_micros.to_string()),
            ("wall_micros", done.wall_micros.to_string()),
            ("deduplicated_tokens", done.deduplicated_tokens.to_string()),
            ("drafted_tokens", done.drafted_tokens.to_string()),
            ("accepted_draft_tokens", done.accepted_draft_tokens.to_string()),
            ("draft_cycles", done.draft_cycles.to_string()),
            ("option_logit_count", done.option_logits.len().to_string()),
        ],
        Event::Error(error) => vec![
            ("kind", "error".to_owned()),
            ("failure_class", format!("{:?}", error.failure_class)),
            ("request_id", error.request_id.to_string()),
            ("retryable", error.retryable.to_string()),
            ("retry_after_seconds", error.retry_after_seconds.to_string()),
            ("capacity_limit", format!("{:?}", error.capacity_limit)),
            ("fits_tokens", error.fits_tokens.to_string()),
            ("code", error.code.clone()),
            ("message_bytes", error.message.len().to_string()),
        ],
        _ => vec![("kind", "other".to_owned())],
    }
}
