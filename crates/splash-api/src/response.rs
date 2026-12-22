//! Complete Chat Completions and the accounting shared by both response modes.

use std::sync::Arc;

use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use splash_core::{ChatOutput, ChatRequest, Completion, FinishReason, Splash, ToolCall, Usage};

use crate::admission::Slot;
use crate::error::ApiError;
use crate::stream::ReplyIdentity;

#[derive(Serialize)]
struct Complete<'a> {
    #[serde(flatten)]
    identity: &'a ReplyIdentity,
    object: &'static str,
    choices: [Choice<'a>; 1],
    #[serde(flatten)]
    accounting: Accounting,
}

#[derive(Serialize)]
struct Choice<'a> {
    index: usize,
    message: Message<'a>,
    finish_reason: &'static str,
}

#[derive(Serialize)]
struct Message<'a> {
    role: &'static str,
    content: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_content: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tool_calls: Vec<Call<'a>>,
}

#[derive(Serialize)]
struct Call<'a> {
    id: &'a str,
    #[serde(rename = "type")]
    kind: &'static str,
    function: Function<'a>,
}

#[derive(Serialize)]
struct Function<'a> {
    name: &'a str,
    arguments: String,
}

impl<'a> TryFrom<&'a ToolCall> for Call<'a> {
    type Error = ApiError;

    fn try_from(call: &'a ToolCall) -> Result<Self, Self::Error> {
        // The wire field is a JSON string containing the typed object.
        let arguments = serde_json::to_string(&call.arguments).map_err(|_| ApiError::internal())?;
        Ok(Self {
            id: &call.id,
            kind: "function",
            function: Function { name: &call.name, arguments },
        })
    }
}

pub(crate) async fn complete(
    splash: &Splash,
    request: ChatRequest,
    identity: &ReplyIdentity,
    slot: &Arc<Slot>,
) -> Result<Response, ApiError> {
    let output = splash.chat(request).await?;
    let completion = output.completion;
    let accounting = Accounting::new(&completion)?;
    // A complete response can hold the turn's entire argument tree. Keep
    // both JSON encodings off the async worker. This task owns no request
    // input, engine handle or socket and cannot send after a disconnect.
    let reply = identity.clone();
    let bytes = slot.blocking(move |_| encode(&output, &reply, accounting)).await?;
    log_completion(identity, &completion, false);
    Ok(([(header::CONTENT_TYPE, "application/json")], bytes).into_response())
}

fn encode(
    output: &ChatOutput,
    identity: &ReplyIdentity,
    accounting: Accounting,
) -> Result<Vec<u8>, ApiError> {
    let message = Message {
        role: "assistant",
        content: (!output.content.is_empty()).then_some(output.content.as_str()),
        reasoning_content: (!output.reasoning_content.is_empty())
            .then_some(output.reasoning_content.as_str()),
        tool_calls: output.tool_calls.iter().map(Call::try_from).collect::<Result<_, _>>()?,
    };
    let choice = Choice {
        index: 0,
        message,
        finish_reason: output.completion.finish_reason.as_str(),
    };
    serde_json::to_vec(&Complete {
        identity,
        object: "chat.completion",
        choices: [choice],
        accounting,
    }).map_err(|_| ApiError::internal())
}

pub(crate) fn log_completion(identity: &ReplyIdentity, completion: &Completion, stream: bool) {
    tracing::info!(
        completion_id = %identity.id,
        stream,
        finish_reason = completion.finish_reason.as_str(),
        prompt_tokens = completion.usage.prompt_tokens,
        completion_tokens = completion.usage.completion_tokens,
        prefill_micros = completion.timings.prefill_micros,
        decode_micros = completion.timings.decode_micros,
        wall_micros = completion.timings.wall_micros,
        "chat completion finished"
    );
}

#[derive(Serialize)]
pub(crate) struct Accounting {
    pub(crate) usage: Counts,
    pub(crate) metrics: Metrics,
    pub(crate) timings: Timings,
}

#[derive(Serialize)]
pub(crate) struct Counts {
    #[serde(flatten)]
    usage: Usage,
    total_tokens: u64,
}

#[derive(Serialize)]
pub(crate) struct Timings {
    prompt_n: u32,
    prompt_ms: f64,
    prompt_per_second: f64,
    predicted_n: u32,
    predicted_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    predicted_per_second: Option<f64>,
    cache_n: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    draft_n: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    draft_n_accepted: Option<u32>,
    // Preserve exact engine intervals for earlier clients and Attach.
    prefill_micros: u64,
    decode_micros: u64,
    wall_micros: u64,
}

#[derive(Serialize)]
pub(crate) struct Metrics {
    prefill: Tokens,
    #[serde(skip_serializing_if = "Option::is_none")]
    decode: Option<Tokens>,
    request_latency: Latency,
    cache: Cache,
    #[serde(skip_serializing_if = "Option::is_none")]
    speculation: Option<Speculation>,
}

#[derive(Serialize)]
struct Tokens {
    tokens: u32,
}

#[derive(Serialize)]
struct Cache {
    matched_tokens: u32,
}

#[derive(Serialize)]
struct Speculation {
    drafted_tokens: u32,
    accepted_draft_tokens: u32,
}

#[derive(Serialize)]
struct Latency {
    start_to_first_token_ms: f64,
    first_token_to_done_ms: f64,
    wall_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    ttft_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    queue_to_start_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream_tokens_per_second: Option<f64>,
}

fn milliseconds(micros: u64) -> f64 {
    micros as f64 / 1_000.0
}

impl Accounting {
    pub(crate) fn new(completion: &Completion) -> Result<Self, ApiError> {
        if completion.finish_reason == FinishReason::Cancelled {
            return Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "request_cancelled",
                "the request was cancelled before it finished",
            ));
        }
        let usage = completion.usage;
        let native = completion.timings;
        let cache_n = usage.prompt_tokens_details.cached_tokens;
        let prefill = usage.prompt_tokens.checked_sub(cache_n).ok_or_else(ApiError::internal)?;
        let speculation = match (native.drafted_tokens, native.accepted_draft_tokens) {
            (None, None) => None,
            (Some(drafted), Some(accepted)) if drafted > 0 && accepted <= drafted => {
                Some(Speculation { drafted_tokens: drafted, accepted_draft_tokens: accepted })
            }
            _ => return Err(ApiError::internal()),
        };
        let prompt_ms = milliseconds(native.prefill_micros);
        let predicted_ms = milliseconds(native.decode_micros);
        let ttft = if usage.completion_tokens > 0 {
            native.wall_micros.checked_sub(native.decode_micros)
        } else {
            None
        };
        // A speculative first emission may contain several tokens. Their
        // time precedes decode. Never infer its size from coalesced deltas.
        let decode = native.first_token_batch_tokens
            .map(|first| {
                usage.completion_tokens.checked_sub(first)
                    .map(|tokens| Tokens { tokens })
                    .ok_or_else(ApiError::internal)
            })
            .transpose()?;
        let rate = decode.as_ref()
            .filter(|count| count.tokens > 0 && predicted_ms > 0.0
                && native.first_token_batch_tokens.is_some_and(|first| first > 0))
            .map(|count| f64::from(count.tokens) * 1_000.0 / predicted_ms);
        Ok(Self {
            usage: Counts { usage, total_tokens: usage.total_tokens() },
            metrics: Metrics {
                prefill: Tokens { tokens: prefill },
                decode,
                request_latency: Latency {
                    start_to_first_token_ms: prompt_ms,
                    first_token_to_done_ms: predicted_ms,
                    wall_ms: milliseconds(native.wall_micros),
                    ttft_ms: ttft.map(milliseconds),
                    queue_to_start_ms: ttft.and_then(|us| us.checked_sub(native.prefill_micros))
                        .map(milliseconds),
                    stream_tokens_per_second: rate,
                },
                cache: Cache { matched_tokens: cache_n },
                speculation,
            },
            timings: Timings {
                prompt_n: usage.prompt_tokens,
                prompt_ms,
                prompt_per_second: if prompt_ms > 0.0 {
                    f64::from(prefill) * 1_000.0 / prompt_ms
                } else {
                    0.0
                },
                predicted_n: usage.completion_tokens,
                predicted_ms,
                predicted_per_second: rate,
                cache_n,
                draft_n: native.drafted_tokens,
                draft_n_accepted: native.accepted_draft_tokens,
                prefill_micros: native.prefill_micros,
                decode_micros: native.decode_micros,
                wall_micros: native.wall_micros,
            },
        })
    }
}
