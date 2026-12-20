//! One managed request: the conversions into the chat layer and the engine,
//! and the task that turns the engine's tokens into text events.

use futures::StreamExt;
use splash_chat::{ChatError, ResolvedSampling, StreamDecoder};
use splash_engine::{EngineError, Finish, RequestEvent, RequestStream, Sampling};

use crate::error::{BUSY_RETRY_SECONDS, Error};
use crate::stream::EventSender;
use crate::types::{
    ChatRequest, Completion, Event, FinishReason, Message, Role, SamplingOptions, Timings, Usage,
};

/// The request as the chat layer reads it. Fields this phase does not serve
/// were refused before this point, so none is passed on.
pub(crate) fn to_chat_request(request: ChatRequest) -> splash_chat::ChatRequest {
    splash_chat::ChatRequest {
        model: request.model.unwrap_or_default(),
        messages: request.messages.into_iter().map(to_chat_message).collect(),
        max_tokens: request.max_tokens,
        sampling: to_chat_sampling(request.sampling),
        unsupported: Vec::new(),
    }
}

fn to_chat_message(message: Message) -> splash_chat::Message {
    let role = match message.role {
        Role::System => splash_chat::Role::System,
        Role::User => splash_chat::Role::User,
        Role::Assistant => splash_chat::Role::Assistant,
    };
    splash_chat::Message::new(role, message.content)
}

fn to_chat_sampling(options: SamplingOptions) -> splash_chat::SamplingOptions {
    splash_chat::SamplingOptions {
        temperature: options.temperature,
        top_p: options.top_p,
        top_k: options.top_k,
        min_p: options.min_p,
        presence_penalty: options.presence_penalty,
        frequency_penalty: options.frequency_penalty,
        repetition_penalty: options.repetition_penalty,
        seed: options.seed,
    }
}

/// The sampling of an engine request; the seed travels beside it.
pub(crate) fn to_engine_sampling(sampling: ResolvedSampling) -> Sampling {
    Sampling {
        temperature: sampling.temperature,
        top_p: sampling.top_p,
        top_k: sampling.top_k,
        presence_penalty: sampling.presence_penalty,
        frequency_penalty: sampling.frequency_penalty,
        repetition_penalty: sampling.repetition_penalty,
        min_p: sampling.min_p,
    }
}

/// A chat layer failure while the library starts.
pub(crate) fn chat_start_error(error: &ChatError) -> Error {
    Error::Start {
        message: error.to_string(),
    }
}

/// A chat layer failure while a request is prepared or decoded.
pub(crate) fn chat_request_error(error: ChatError) -> Error {
    match error {
        ChatError::Unsupported { field } => Error::Unsupported {
            field: field.name().to_owned(),
        },
        ChatError::InvalidMessages { reason } => Error::InvalidRequest {
            field: "messages".to_owned(),
            message: reason.to_owned(),
        },
        ChatError::InvalidField { field, requirement } => Error::InvalidRequest {
            field: field.to_owned(),
            message: format!("{field} must be {requirement}"),
        },
        ChatError::ContextLength {
            prompt_tokens,
            limit,
        } => Error::ContextLength {
            prompt_tokens,
            limit,
        },
        other => Error::Internal {
            message: other.to_string(),
        },
    }
}

/// An engine failure while the library starts.
pub(crate) fn engine_start_error(error: &EngineError) -> Error {
    Error::Start {
        message: error.to_string(),
    }
}

/// An engine failure of a call made after the start.
pub(crate) fn engine_error(error: EngineError) -> Error {
    match error {
        EngineError::Busy => Error::EngineBusy {
            retry_after_seconds: BUSY_RETRY_SECONDS,
        },
        EngineError::Recovering {
            retry_after_seconds,
        } => Error::EngineRecovering {
            retry_after_seconds,
        },
        EngineError::Failed { reason } => Error::EngineFailed { reason },
        EngineError::Request {
            code,
            message,
            retryable,
            retry_after_seconds,
            fits_tokens: _,
        } => Error::EngineRequest {
            code,
            message,
            retryable,
            retry_after_seconds,
        },
        EngineError::Stopped => Error::Stopped,
        EngineError::Protocol { message } | EngineError::Io { message } => {
            Error::Internal { message }
        }
        other @ (EngineError::Spawn { .. }
        | EngineError::StartFailed { .. }
        | EngineError::ReadyTimeout { .. }) => Error::Start {
            message: other.to_string(),
        },
    }
}

fn to_completion(completion: splash_engine::Completion) -> Completion {
    Completion {
        finish_reason: match completion.finish {
            Finish::Stop => FinishReason::Stop,
            Finish::Length => FinishReason::Length,
            Finish::Cancelled => FinishReason::Cancelled,
        },
        usage: Usage {
            prompt_tokens: completion.prompt_tokens,
            completion_tokens: completion.completion_tokens,
        },
        timings: Timings {
            prefill_micros: completion.prefill_micros,
            decode_micros: completion.decode_micros,
            wall_micros: completion.wall_micros,
        },
    }
}

/// Reads one request's engine events and sends them on as text events until
/// the request ends or its consumer is gone. Returning drops the engine
/// stream, which cancels a request that has not ended.
pub(crate) async fn pump(
    mut stream: RequestStream,
    mut decoder: StreamDecoder,
    sender: EventSender,
) {
    let request_id = stream.request_id();
    loop {
        // Both branches are cancellation-safe: `closed` holds no data and the
        // engine stream keeps an event until a poll returns it.
        let event = tokio::select! {
            biased;
            () = sender.closed() => {
                tracing::debug!(request_id, "the consumer dropped the stream; cancelling");
                return;
            }
            event = stream.next() => event,
        };
        match event {
            Some(RequestEvent::Started {
                matched_prompt_tokens,
            }) => {
                tracing::debug!(request_id, matched_prompt_tokens, "request started");
            }
            Some(RequestEvent::Tokens(tokens)) => match decoder.push(&tokens) {
                Ok(text) if text.is_empty() => {}
                Ok(text) => {
                    if sender.send(Ok(Event::Content(text))).await.is_err() {
                        return;
                    }
                }
                Err(error) => {
                    let _ = sender.send(Err(chat_request_error(error))).await;
                    return;
                }
            },
            Some(RequestEvent::Done(completion)) => {
                let tail = decoder.finish();
                if !tail.is_empty() && sender.send(Ok(Event::Content(tail))).await.is_err() {
                    return;
                }
                tracing::debug!(
                    request_id,
                    prompt_tokens = completion.prompt_tokens,
                    completion_tokens = completion.completion_tokens,
                    prefill_micros = completion.prefill_micros,
                    decode_micros = completion.decode_micros,
                    "request done"
                );
                let _ = sender.send(Ok(Event::Done(to_completion(completion)))).await;
                return;
            }
            Some(RequestEvent::Failed(error)) => {
                tracing::debug!(request_id, error = %error, "request failed");
                let _ = sender.send(Err(engine_error(error))).await;
                return;
            }
            None => {
                let _ = sender.send(Err(Error::Stopped)).await;
                return;
            }
        }
    }
}
