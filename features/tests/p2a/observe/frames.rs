//! Read native counts and committed tokens independently of the gateway and
//! protocol decoder. Offsets follow the pinned Protocol.cpp encode functions.

use std::sync::Arc;
use std::time::Instant;

use splash_core::{FrameType, Observation};
use splash_protocol::RequestFrame;

use super::{Fault, Request, Result, unique};

#[derive(Clone)]
pub struct Frame {
    pub kind: FrameType,
    pub at: Instant,
    pub bytes: usize,
    pub request_id: Option<u64>,
    payload: Option<Arc<[u8]>>,
}

impl Frame {
    pub(super) fn capture(kind: FrameType, payload: &[u8], at: Instant, capture: bool) -> Self {
        Self {
            kind,
            at,
            bytes: payload.len(),
            request_id: payload.first_chunk().copied().map(u64::from_le_bytes),
            payload: capture.then(|| Arc::from(payload)),
        }
    }

    /// Full v20 payload without the frame header. Scoped to this snapshot.
    /// Missing capture is never interpreted as an empty mask or zero pixels.
    pub fn payload(&self) -> Result<&[u8]> {
        self.payload.as_deref().ok_or(Fault::Blocked("frame content not captured"))
    }
}

/// Counts and timings only. Native reason codes are 0 Stop, 1 Length, 2 Cancelled.
#[derive(Clone, Copy)]
pub struct Done {
    pub request_id: u64,
    pub reason: u8,
    pub bounded: bool,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub prefill_micros: u64,
    pub decode_micros: u64,
    pub wall_micros: u64,
    pub deduplicated_tokens: u32,
    pub drafted_tokens: u32,
    pub accepted_draft_tokens: u32,
    pub draft_cycles: u32,
}

#[derive(Clone, Copy)]
pub struct Start {
    pub request_id: u64,
    pub lane: u32,
    pub matched_prompt_tokens: u32,
    pub prefix_tokens: u32,
}

const MALFORMED: Fault = Fault::Fail("invalid private frame layout");

fn field<const N: usize>(payload: &[u8], at: usize) -> Result<[u8; N]> {
    payload.get(at..).and_then(<[u8]>::first_chunk::<N>).copied().ok_or(MALFORMED)
}

fn word(payload: &[u8], at: usize) -> Result<u32> {
    field(payload, at).map(u32::from_le_bytes)
}

impl Request {
    /// Count only observed pipe reads and completed writes. Submission and
    /// projection notifications alone do not count as engine traffic.
    pub fn count(&self, kind: FrameType) -> usize {
        self.frames.iter().filter(|frame| frame.kind == kind).count()
    }

    fn one(&self, kind: FrameType) -> Result<&Frame> {
        unique(self.frames.iter().filter(|frame| frame.kind == kind))
    }

    /// Require one actual Request write and the same ID across every frame
    /// on this route, including Stop/Cancel writes racing terminal delivery.
    pub fn engine_id(&self) -> Result<u64> {
        let submitted = unique(self.core.iter().filter_map(|(_, event)| match event {
            Observation::Submitted { request_id } => Some(*request_id),
            _ => None,
        }))?;
        self.one(FrameType::Request)?;
        if submitted == 0 || self.frames.iter().any(|frame| frame.request_id != Some(submitted)) {
            return Err(Fault::Fail("private request ID mismatch"));
        }
        Ok(submitted)
    }

    /// Convenience view for sampling, deadlines, salt, priority and spans.
    /// The raw bytes remain available for independent comparisons.
    pub fn sent(&self) -> Result<RequestFrame> {
        self.engine_id()?;
        RequestFrame::decode(self.one(FrameType::Request)?.payload()?).map_err(|_| MALFORMED)
    }

    pub fn start(&self) -> Result<Start> {
        let request_id = self.engine_id()?;
        let payload = self.one(FrameType::Start)?.payload()?;
        if payload.len() != 27 {
            return Err(MALFORMED);
        }
        Ok(Start {
            request_id,
            lane: word(payload, 8)?,
            matched_prompt_tokens: word(payload, 12)?,
            prefix_tokens: word(payload, 16)?,
        })
    }

    pub fn done(&self) -> Result<Done> {
        let request_id = self.engine_id()?;
        let payload = self.one(FrameType::Done)?.payload()?;
        // All adopted requests are generation, never option scoring.
        if payload.len() != 62 || word(payload, 58)? != 0 {
            return Err(MALFORMED);
        }
        let [reason, bounded] = field::<2>(payload, 8)?;
        if reason > 2 || bounded > 1 {
            return Err(MALFORMED);
        }
        Ok(Done {
            request_id,
            reason,
            bounded: bounded == 1,
            prompt_tokens: word(payload, 10)?,
            completion_tokens: word(payload, 14)?,
            prefill_micros: u64::from_le_bytes(field(payload, 18)?),
            decode_micros: u64::from_le_bytes(field(payload, 26)?),
            wall_micros: u64::from_le_bytes(field(payload, 34)?),
            deduplicated_tokens: word(payload, 42)?,
            drafted_tokens: word(payload, 46)?,
            accepted_draft_tokens: word(payload, 50)?,
            draft_cycles: word(payload, 54)?,
        })
    }

    /// Preserve all native IDs including EOS and special tokens. Each case
    /// decides which reviewed boundaries are excluded from its comparison.
    pub fn committed(&self) -> Result<Vec<u32>> {
        let done = self.done()?;
        let mut tokens = Vec::new();
        for frame in self.frames.iter().filter(|frame| frame.kind == FrameType::Tokens) {
            let payload = frame.payload()?;
            let offset = word(payload, 8)? as usize;
            let count = word(payload, 12)? as usize;
            let (words, rest) = payload.get(16..).ok_or(MALFORMED)?.as_chunks::<4>();
            if offset != tokens.len() || count == 0 || words.len() != count || !rest.is_empty() {
                return Err(Fault::Fail("committed token sequence mismatch"));
            }
            tokens.extend(words.iter().copied().map(u32::from_le_bytes));
        }
        if tokens.len() != done.completion_tokens as usize {
            return Err(Fault::Fail("committed token count differs from Done"));
        }
        Ok(tokens)
    }
}
