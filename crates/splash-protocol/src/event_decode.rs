//! Decoders for the engine events.
//!
//! Each decoder applies the checks the reference client applies in
//! `_decode_event` (`server/protocol.py`), with the same issue codes. An
//! event that fails them means the stream is no longer trusted.

use crate::enums::{
    CapacityLimit, FailureClass, FinishReason, FrameType, ReuseEnd, ShortfallBound,
    StartFailureKind, StateSource,
};
use crate::error::ProtocolError;
use crate::event::{
    DoneEvent, ErrorEvent, Event, MaskRequestEvent, PixelsRequestEvent, PromptProgressEvent,
    ReadyEvent, StartEvent, StartFailedEvent, StatusJsonEvent, TokensEvent, WarmingEvent,
};
use crate::header::{Frame, check_payload_len};
use crate::limits::{
    MAX_ERROR_STRING_BYTES, MAX_MASK_WORDS, MAX_PROMPT_TOKENS, MIN_SCORE_TOKENS, NO_MASK_PARENT,
    STATUS_JSON_FIXED_BYTES,
};
use crate::wire::Reader;

fn count(frame_type: FrameType, reason: &'static str) -> ProtocolError {
    ProtocolError::InvalidCount { frame_type, reason }
}

fn undefined(frame_type: FrameType, field: &'static str, value: u8) -> ProtocolError {
    ProtocolError::InvalidEnumValue {
        frame_type,
        field,
        value: u32::from(value),
    }
}

fn zero_id(frame_type: FrameType) -> ProtocolError {
    ProtocolError::InvalidRequestId { frame_type }
}

fn classification(reason: &'static str) -> ProtocolError {
    ProtocolError::InvalidErrorClassification { reason }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

impl Event {
    /// Decodes and validates one engine event.
    ///
    /// # Errors
    ///
    /// Returns an unexpected-frame-type error for a client frame, a
    /// frame-too-large or invalid-payload-length error for a payload outside
    /// its bounds or not matching its counts, and the engine's issue code for
    /// an event that breaks its own rules.
    pub fn decode(frame: &Frame) -> Result<Self, ProtocolError> {
        let frame_type = frame.frame_type;
        check_payload_len(frame_type, frame.payload.len() as u64)?;
        let payload: &[u8] = &frame.payload;
        match frame_type {
            FrameType::Ready => decode_ready(payload).map(Self::Ready),
            FrameType::Start => decode_start(payload).map(Self::Start),
            FrameType::Tokens => decode_tokens(payload).map(Self::Tokens),
            FrameType::MaskRequest => decode_mask_request(payload).map(Self::MaskRequest),
            FrameType::Done => decode_done(payload).map(Self::Done),
            FrameType::Error => decode_error(payload).map(Self::Error),
            FrameType::StatusJson => decode_status_json(frame).map(Self::StatusJson),
            FrameType::PromptProgress => decode_prompt_progress(payload).map(Self::PromptProgress),
            FrameType::StartFailed => decode_start_failed(payload).map(Self::StartFailed),
            FrameType::Warming => decode_warming(payload).map(Self::Warming),
            FrameType::PixelsRequest => decode_pixels_request(payload).map(Self::PixelsRequest),
            FrameType::Request
            | FrameType::Cancel
            | FrameType::MaskResponse
            | FrameType::StatusRequest
            | FrameType::ReleaseRequest
            | FrameType::Stop
            | FrameType::GpuShare
            | FrameType::ImagePixels => Err(ProtocolError::UnexpectedFrameType { frame_type }),
        }
    }
}

fn decode_warming(payload: &[u8]) -> Result<WarmingEvent, ProtocolError> {
    let mut reader = Reader::new(FrameType::Warming, payload);
    let steps_done = reader.u32()?;
    let steps = reader.u32()?;
    reader.finish()?;
    if steps == 0 || steps_done > steps {
        return Err(count(FrameType::Warming, "warming steps are invalid"));
    }
    Ok(WarmingEvent { steps_done, steps })
}

fn decode_ready(payload: &[u8]) -> Result<ReadyEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::Ready;
    let mut reader = Reader::new(FRAME, payload);
    let max_concurrent_requests = reader.u32()?;
    let max_context_tokens = reader.u32()?;
    let vision = reader.u8()?;
    let vocabulary_size = reader.u32()?;
    let mask_rows = reader.u32()?;
    let stop_count = reader.u32()?;
    reader.require_remaining(
        u64::from(stop_count) * 4,
        "stop token count does not match the payload",
    )?;
    let stop_tokens = reader.words(stop_count)?;
    if vision > 1 {
        return Err(undefined(FRAME, "vision", vision));
    }
    if max_concurrent_requests == 0
        || max_context_tokens == 0
        || vocabulary_size == 0
        || mask_rows == 0
        || stop_tokens.is_empty()
    {
        return Err(count(
            FRAME,
            "capacities and stop tokens must be non-zero",
        ));
    }
    if stop_tokens.iter().any(|token| *token >= vocabulary_size) {
        return Err(count(FRAME, "a stop token is outside the vocabulary"));
    }
    Ok(ReadyEvent {
        max_concurrent_requests,
        max_context_tokens,
        vision: vision == 1,
        vocabulary_size,
        mask_rows,
        stop_tokens,
    })
}

fn decode_start_failed(payload: &[u8]) -> Result<StartFailedEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::StartFailed;
    let mut reader = Reader::new(FRAME, payload);
    let kind = reader.u8()?;
    let bound = reader.u8()?;
    let required_bytes = reader.u64()?;
    let budget_bytes = reader.u64()?;
    let plan_context_tokens = reader.u32()?;
    let message_len = reader.u32()?;
    reader.require_remaining(
        u64::from(message_len),
        "message length does not match the payload",
    )?;
    let message = text(reader.slice(message_len as usize)?);
    Ok(StartFailedEvent {
        kind: StartFailureKind::from_wire(kind).ok_or(undefined(FRAME, "kind", kind))?,
        bound: ShortfallBound::from_wire(bound).ok_or(undefined(FRAME, "bound", bound))?,
        required_bytes,
        budget_bytes,
        plan_context_tokens,
        message,
    })
}

fn decode_start(payload: &[u8]) -> Result<StartEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::Start;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let lane = reader.u32()?;
    let matched_prompt_tokens = reader.u32()?;
    let prefix_tokens = reader.u32()?;
    let state_source = reader.u8()?;
    let lost_state = reader.u8()?;
    let reuse_end = reader.u8()?;
    let reuse_end_tokens = reader.u32()?;
    reader.finish()?;
    if request_id == 0 {
        return Err(zero_id(FRAME));
    }
    if lost_state > 1 {
        return Err(undefined(FRAME, "lost_state", lost_state));
    }
    Ok(StartEvent {
        request_id,
        lane,
        matched_prompt_tokens,
        prefix_tokens,
        state_source: StateSource::from_wire(state_source)
            .ok_or(undefined(FRAME, "state_source", state_source))?,
        lost_state: lost_state == 1,
        reuse_end: ReuseEnd::from_wire(reuse_end)
            .ok_or(undefined(FRAME, "reuse_end", reuse_end))?,
        reuse_end_tokens,
    })
}

fn decode_prompt_progress(payload: &[u8]) -> Result<PromptProgressEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::PromptProgress;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let processed_tokens = reader.u32()?;
    let elapsed_micros = reader.u64()?;
    reader.finish()?;
    if request_id == 0 || processed_tokens > MAX_PROMPT_TOKENS {
        return Err(count(FRAME, "request id or token count is invalid"));
    }
    Ok(PromptProgressEvent {
        request_id,
        processed_tokens,
        elapsed_micros,
    })
}

fn decode_tokens(payload: &[u8]) -> Result<TokensEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::Tokens;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let sequence_offset = reader.u32()?;
    let token_count = reader.u32()?;
    reader.require_remaining(
        u64::from(token_count) * 4,
        "token count does not match the payload",
    )?;
    let tokens = reader.words(token_count)?;
    if request_id == 0 {
        return Err(zero_id(FRAME));
    }
    if tokens.is_empty() {
        return Err(ProtocolError::LimitExceeded {
            frame_type: FRAME,
            reason: "a tokens frame must carry at least one token",
        });
    }
    if sequence_offset.checked_add(token_count).is_none() {
        return Err(ProtocolError::IntegerOverflow {
            frame_type: FRAME,
            reason: "sequence range overflows u32",
        });
    }
    Ok(TokensEvent {
        request_id,
        sequence_offset,
        tokens,
    })
}

fn decode_mask_request(payload: &[u8]) -> Result<MaskRequestEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::MaskRequest;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let mask_request_id = reader.u64()?;
    let words_per_mask = reader.u32()?;
    let token_count = reader.u32()?;
    reader.require_remaining(
        u64::from(token_count) * 8,
        "simulation token count does not match the payload",
    )?;
    let simulation_tokens = reader.words(token_count)?;
    let parents = reader.words(token_count)?;
    if request_id == 0 || mask_request_id == 0 {
        return Err(zero_id(FRAME));
    }
    let is_tree = parents.iter().enumerate().all(|(row, parent)| {
        if row == 0 {
            *parent == NO_MASK_PARENT
        } else {
            (*parent as usize) < row
        }
    });
    if !is_tree {
        return Err(ProtocolError::InvalidConstraint {
            frame_type: FRAME,
            reason: "simulation tokens are not a tree whose parents come first",
        });
    }
    if words_per_mask == 0 {
        return Err(count(FRAME, "words per mask must be non-zero"));
    }
    let mask_words = u64::from(words_per_mask) * (u64::from(token_count) + 1);
    if mask_words > u64::from(MAX_MASK_WORDS) {
        return Err(ProtocolError::LimitExceeded {
            frame_type: FRAME,
            reason: "the answer would exceed the mask word limit",
        });
    }
    Ok(MaskRequestEvent {
        request_id,
        mask_request_id,
        words_per_mask,
        simulation_tokens,
        parents,
    })
}

fn decode_pixels_request(payload: &[u8]) -> Result<PixelsRequestEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::PixelsRequest;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let span_count = reader.u32()?;
    reader.require_remaining(
        u64::from(span_count) * 4,
        "span count does not match the payload",
    )?;
    let spans = reader.words(span_count)?;
    if request_id == 0 {
        return Err(zero_id(FRAME));
    }
    if spans.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(count(FRAME, "spans must be ascending and distinct"));
    }
    Ok(PixelsRequestEvent { request_id, spans })
}

fn decode_done(payload: &[u8]) -> Result<DoneEvent, ProtocolError> {
    const FRAME: FrameType = FrameType::Done;
    let mut reader = Reader::new(FRAME, payload);
    let request_id = reader.u64()?;
    let reason_raw = reader.u8()?;
    let bounded = reader.u8()?;
    let prompt_tokens = reader.u32()?;
    let completion_tokens = reader.u32()?;
    let prefill_micros = reader.u64()?;
    let decode_micros = reader.u64()?;
    let wall_micros = reader.u64()?;
    let deduplicated_tokens = reader.u32()?;
    let drafted_tokens = reader.u32()?;
    let accepted_draft_tokens = reader.u32()?;
    let draft_cycles = reader.u32()?;
    let logit_count = reader.u32()?;
    reader.require_remaining(
        u64::from(logit_count) * 4,
        "option logit count does not match the payload",
    )?;
    let option_logits: Vec<f32> = reader
        .words(logit_count)?
        .into_iter()
        .map(f32::from_bits)
        .collect();
    let reason =
        FinishReason::from_wire(reason_raw).ok_or(undefined(FRAME, "reason", reason_raw))?;
    if request_id == 0 {
        return Err(zero_id(FRAME));
    }
    if bounded > 1 || (bounded == 1 && reason != FinishReason::Length) {
        return Err(undefined(FRAME, "bounded", bounded));
    }
    let event = DoneEvent {
        request_id,
        reason,
        bounded: bounded == 1,
        prompt_tokens,
        completion_tokens,
        prefill_micros,
        decode_micros,
        wall_micros,
        deduplicated_tokens,
        drafted_tokens,
        accepted_draft_tokens,
        draft_cycles,
        option_logits,
    };
    check_done_counts(&event)?;
    Ok(event)
}

fn check_done_counts(event: &DoneEvent) -> Result<(), ProtocolError> {
    const FRAME: FrameType = FrameType::Done;
    if event.accepted_draft_tokens > event.drafted_tokens
        || event.draft_cycles > event.drafted_tokens
        || (event.drafted_tokens != 0 && event.draft_cycles == 0)
    {
        return Err(count(FRAME, "speculative counts are inconsistent"));
    }
    if event.option_logits.is_empty() {
        return Ok(());
    }
    let scored_validly = event.option_logits.len() >= MIN_SCORE_TOKENS as usize
        && event.option_logits.iter().all(|logit| logit.is_finite())
        && event.reason == FinishReason::Stop
        && event.completion_tokens == 0
        && event.decode_micros == 0
        && event.drafted_tokens == 0;
    if !scored_validly {
        return Err(count(
            FRAME,
            "a scored done needs 2..255 finite logits, a stop and no completion or decode activity",
        ));
    }
    Ok(())
}

fn decode_error(payload: &[u8]) -> Result<ErrorEvent, ProtocolError> {
    let mut reader = Reader::new(FrameType::Error, payload);
    let class_raw = reader.u8()?;
    let retryable = reader.u8()?;
    let retry_after_seconds = reader.u32()?;
    let request_id = reader.u64()?;
    let limit_raw = reader.u8()?;
    let fits_tokens = reader.u32()?;
    let code_len = reader.u32()?;
    let message_len = reader.u32()?;
    if retryable > 1 {
        return Err(reader.length_error("retryable must be 0 or 1"));
    }
    reader.require_remaining(
        u64::from(code_len) + u64::from(message_len),
        "string lengths do not match the payload",
    )?;
    let failure_class = FailureClass::from_wire(class_raw)
        .ok_or(classification("failure class is not defined"))?;
    let is_request_error = failure_class == FailureClass::RequestError;
    if is_request_error != (request_id != 0) {
        return Err(classification(
            "only request errors carry a non-zero request id",
        ));
    }
    let longest = u64::from(code_len.max(message_len));
    if code_len == 0 || longest > MAX_ERROR_STRING_BYTES {
        return Err(ProtocolError::LimitExceeded {
            frame_type: FrameType::Error,
            reason: "code is empty, or code or message exceeds its limit",
        });
    }
    if retry_after_seconds != 0 && retryable == 0 {
        return Err(classification("only a retryable error says when to retry"));
    }
    let capacity_limit = CapacityLimit::from_wire(limit_raw).ok_or(undefined(
        FrameType::Error,
        "capacity_limit",
        limit_raw,
    ))?;
    let has_limit = capacity_limit != CapacityLimit::None;
    if (has_limit && !is_request_error) || (fits_tokens != 0 && !has_limit) {
        return Err(classification(
            "only a request's capacity failure says what fits",
        ));
    }
    let code = text(reader.slice(code_len as usize)?);
    let message = text(reader.slice(message_len as usize)?);
    Ok(ErrorEvent {
        failure_class,
        request_id,
        retryable: retryable == 1,
        retry_after_seconds,
        capacity_limit,
        fits_tokens,
        code,
        message,
    })
}

fn decode_status_json(frame: &Frame) -> Result<StatusJsonEvent, ProtocolError> {
    let mut reader = Reader::new(FrameType::StatusJson, &frame.payload);
    let correlation_id = reader.u64()?;
    if reader.remaining() == 0 {
        return Err(ProtocolError::LimitExceeded {
            frame_type: FrameType::StatusJson,
            reason: "status JSON is empty",
        });
    }
    let json_start = STATUS_JSON_FIXED_BYTES as usize;
    Ok(StatusJsonEvent {
        correlation_id,
        json: frame.payload.slice(json_start..),
    })
}
