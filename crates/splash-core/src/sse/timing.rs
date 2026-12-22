//! Join the finish chunk's timings to the following usage and metrics.
//! A Phase 1 server puts its microseconds alongside usage instead.

use serde::Deserialize;

use super::malformed;
use crate::{Error, Timings, Usage};

#[derive(Deserialize)]
pub(super) struct Counts {
    #[serde(flatten)]
    usage: Usage,
    total_tokens: u64,
}

#[derive(Deserialize)]
pub(super) struct Metrics {
    request_latency: Option<Latency>,
    decode: Option<Decode>,
}

#[derive(Deserialize)]
struct Decode {
    tokens: Option<u32>,
}

#[derive(Deserialize)]
struct Latency {
    wall_ms: Option<f64>,
}

#[derive(Deserialize)]
pub(super) struct WireTimings {
    prompt_n: Option<u32>,
    predicted_n: Option<u32>,
    cache_n: Option<u32>,
    prompt_ms: Option<f64>,
    predicted_ms: Option<f64>,
    prefill_micros: Option<u64>,
    decode_micros: Option<u64>,
    wall_micros: Option<u64>,
    first_token_batch_tokens: Option<u32>,
    draft_n: Option<u32>,
    draft_n_accepted: Option<u32>,
}

impl WireTimings {
    pub(super) fn join(
        self,
        counts: Counts,
        metrics: Option<Metrics>,
    ) -> Result<(Usage, Timings), Error> {
        let usage = counts.usage;
        let cached = usage.prompt_tokens_details.cached_tokens;
        if usage.total_tokens() != counts.total_tokens
            || cached > usage.prompt_tokens
            || usage.completion_tokens_details.reasoning_tokens > usage.completion_tokens
            || self.prompt_n.is_some_and(|n| n != usage.prompt_tokens)
            || self.predicted_n.is_some_and(|n| n != usage.completion_tokens)
            || self.cache_n.is_some_and(|n| n != cached)
        {
            return Err(malformed("usage and timing counts disagree"));
        }
        match (self.draft_n, self.draft_n_accepted) {
            (None, None) => {}
            (Some(proposed), Some(accepted)) if proposed > 0 && accepted <= proposed => {}
            _ => return Err(malformed("invalid draft token counts")),
        }
        // Upstream excludes the entire first native batch from decode.tokens.
        // SSE delta boundaries do not reveal how the engine batched tokens.
        let decoded = metrics
            .as_ref()
            .and_then(|m| m.decode.as_ref())
            .and_then(|d| d.tokens);
        let mut first = self.first_token_batch_tokens;
        if let Some(decoded) = decoded {
            let observed = usage
                .completion_tokens
                .checked_sub(decoded)
                .ok_or_else(|| malformed("decode count exceeds completion count"))?;
            if first.is_some_and(|n| n != observed) {
                return Err(malformed("first emission and decode counts disagree"));
            }
            first = Some(observed);
        }
        if first.is_some_and(|n| n > usage.completion_tokens) {
            return Err(malformed("first emission exceeds completion count"));
        }
        let wall = metrics.and_then(|m| m.request_latency).and_then(|latency| latency.wall_ms);
        let timings = Timings {
            prefill_micros: micros(self.prefill_micros, self.prompt_ms)?,
            decode_micros: micros(self.decode_micros, self.predicted_ms)?,
            wall_micros: micros(self.wall_micros, wall)?,
            first_token_batch_tokens: first.filter(|&count| count > 0),
            drafted_tokens: self.draft_n,
            accepted_draft_tokens: self.draft_n_accepted,
        };
        Ok((usage, timings))
    }
}

fn micros(exact: Option<u64>, millis: Option<f64>) -> Result<u64, Error> {
    if let Some(ms) = millis {
        let value = (ms * 1000.0).round();
        if !(0.0..u64::MAX as f64).contains(&value) || ms < 0.0 {
            return Err(malformed("invalid timing interval"));
        }
        return Ok(exact.unwrap_or(value as u64));
    }
    exact.ok_or_else(|| malformed("missing timing interval"))
}
