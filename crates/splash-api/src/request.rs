//! The chat completions request body: what is read, what is refused.
//!
//! A field set to `null` is one left out. A field of a later phase is refused
//! with 400 naming it, never ignored. Keys this server does not know, such as
//! `user`, are ignored.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;
use splash_core::{ChatRequest, Message, Role, SamplingOptions};

use crate::error::ApiError;

/// Top-level fields of later phases, and fields that would change what is
/// generated if they were dropped.
const REFUSED_FIELDS: &[&str] = &[
    "tools",
    "tool_choice",
    "parallel_tool_calls",
    "functions",
    "function_call",
    "response_format",
    "stop",
    "reasoning_effort",
    "reasoning",
    "thinking",
    "enable_thinking",
    "thinking_token_budget",
    "preserve_thinking",
    "chat_template_kwargs",
    "ignore_eos",
    "return_progress",
    "priority",
    "cache_salt",
];

/// Message fields of later phases.
const REFUSED_MESSAGE_FIELDS: &[&str] = &[
    "tool_calls",
    "tool_call_id",
    "function_call",
    "tools",
    "reasoning_content",
    "reasoning",
    "audio",
];

/// The body as it arrives. Every known key is kept as raw JSON so that a
/// wrong type is answered with the field's name; `rest` holds every other key.
#[derive(Deserialize)]
pub(crate) struct ChatBody {
    #[serde(default)]
    model: Option<Value>,
    #[serde(default)]
    messages: Option<Value>,
    #[serde(default)]
    stream: Option<Value>,
    #[serde(default)]
    stream_options: Option<Value>,
    #[serde(default)]
    max_tokens: Option<Value>,
    #[serde(default)]
    max_completion_tokens: Option<Value>,
    #[serde(default)]
    temperature: Option<Value>,
    #[serde(default)]
    top_p: Option<Value>,
    #[serde(default)]
    top_k: Option<Value>,
    #[serde(default)]
    min_p: Option<Value>,
    #[serde(default)]
    presence_penalty: Option<Value>,
    #[serde(default)]
    frequency_penalty: Option<Value>,
    #[serde(default)]
    repetition_penalty: Option<Value>,
    #[serde(default)]
    seed: Option<Value>,
    #[serde(default)]
    timeout: Option<Value>,
    #[serde(default)]
    n: Option<Value>,
    #[serde(default)]
    logprobs: Option<Value>,
    #[serde(default)]
    top_logprobs: Option<Value>,
    #[serde(default)]
    logit_bias: Option<Value>,
    #[serde(flatten)]
    rest: BTreeMap<String, Value>,
}

/// A body that passed every check made before the engine is asked.
pub(crate) struct ParsedChat {
    /// The request for the library.
    pub(crate) request: ChatRequest,
    /// Whether the reply is streamed.
    pub(crate) stream: bool,
    /// Whether a streamed reply ends with a usage chunk.
    pub(crate) include_usage: bool,
}

impl ChatBody {
    /// Checks the body and turns it into a library request.
    pub(crate) fn parse(self) -> Result<ParsedChat, ApiError> {
        self.refuse_unserved()?;
        let stream = boolean("stream", self.stream.as_ref())?.unwrap_or(false);
        let include_usage = include_usage(self.stream_options.as_ref())?;
        let max_tokens = match integer(
            "max_completion_tokens",
            self.max_completion_tokens.as_ref(),
        )? {
            Some(tokens) => Some(tokens),
            None => integer("max_tokens", self.max_tokens.as_ref())?,
        };
        let sampling = self.sampling()?;
        let deadline = timeout(self.timeout.as_ref())?;
        let model = model(self.model)?;
        let mut request = ChatRequest::new(messages(self.messages)?);
        request.model = model;
        request.max_tokens = max_tokens;
        request.sampling = sampling;
        request.deadline = deadline;
        Ok(ParsedChat {
            request,
            stream,
            include_usage,
        })
    }

    /// Refuses the fields of later phases and the values upstream refuses.
    fn refuse_unserved(&self) -> Result<(), ApiError> {
        let refused = REFUSED_FIELDS
            .iter()
            .find(|name| self.rest.get(**name).is_some_and(|value| !value.is_null()));
        if let Some(name) = refused {
            return Err(ApiError::unsupported(name));
        }
        let single = self.n.as_ref().is_none_or(|n| n.as_i64() == Some(1));
        if !single {
            return Err(ApiError::invalid_field(
                "n",
                "n must be 1: more than one choice is not supported",
            ));
        }
        if !matches!(self.logprobs, None | Some(Value::Bool(false))) {
            return Err(ApiError::unsupported("logprobs"));
        }
        if self.top_logprobs.is_some() {
            return Err(ApiError::unsupported("top_logprobs"));
        }
        let no_bias = match &self.logit_bias {
            None => true,
            Some(Value::Object(bias)) => bias.is_empty(),
            Some(_) => false,
        };
        if !no_bias {
            return Err(ApiError::unsupported("logit_bias"));
        }
        Ok(())
    }

    fn sampling(&self) -> Result<SamplingOptions, ApiError> {
        // SamplingOptions is non-exhaustive: it is built from its default.
        #[allow(clippy::field_reassign_with_default)]
        let sampling = {
            let mut sampling = SamplingOptions::default();
            sampling.temperature = number("temperature", self.temperature.as_ref())?;
            sampling.top_p = number("top_p", self.top_p.as_ref())?;
            sampling.top_k = integer("top_k", self.top_k.as_ref())?;
            sampling.min_p = number("min_p", self.min_p.as_ref())?;
            sampling.presence_penalty =
                number("presence_penalty", self.presence_penalty.as_ref())?;
            sampling.frequency_penalty =
                number("frequency_penalty", self.frequency_penalty.as_ref())?;
            sampling.repetition_penalty =
                number("repetition_penalty", self.repetition_penalty.as_ref())?;
            sampling.seed = seed(self.seed.as_ref())?;
            sampling
        };
        Ok(sampling)
    }
}

fn must_be(field: &str, requirement: &str) -> ApiError {
    ApiError::invalid_field(field, format!("{field} must be {requirement}"))
}

fn boolean(field: &str, value: Option<&Value>) -> Result<Option<bool>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(flag)) => Ok(Some(*flag)),
        Some(_) => Err(must_be(field, "true or false")),
    }
}

fn number(field: &str, value: Option<&Value>) -> Result<Option<f64>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number
            .as_f64()
            .map(Some)
            .ok_or_else(|| must_be(field, "a number")),
        Some(_) => Err(must_be(field, "a number")),
    }
}

fn integer(field: &str, value: Option<&Value>) -> Result<Option<i64>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number
            .as_i64()
            .map(Some)
            .ok_or_else(|| must_be(field, "an integer")),
        Some(_) => Err(must_be(field, "an integer")),
    }
}

/// A seed: any integer JSON can write from -2^63 to 2^64 - 1.
fn seed(value: Option<&Value>) -> Result<Option<i128>, ApiError> {
    let Some(Value::Number(number)) = value else {
        return match value {
            None | Some(Value::Null) => Ok(None),
            Some(_) => Err(must_be("seed", "an integer")),
        };
    };
    number
        .as_i64()
        .map(i128::from)
        .or_else(|| number.as_u64().map(i128::from))
        .map(Some)
        .ok_or_else(|| must_be("seed", "an integer"))
}

/// The request's own time limit in seconds, which can only shorten the
/// server's.
fn timeout(value: Option<&Value>) -> Result<Option<Duration>, ApiError> {
    let Some(seconds) = number("timeout", value)? else {
        return Ok(None);
    };
    let requirement = "a positive number of seconds";
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err(must_be("timeout", requirement));
    }
    Duration::try_from_secs_f64(seconds)
        .map(Some)
        .map_err(|_| must_be("timeout", requirement))
}

fn include_usage(stream_options: Option<&Value>) -> Result<bool, ApiError> {
    match stream_options {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Object(options)) => {
            let flag = boolean("stream_options.include_usage", options.get("include_usage"))?;
            Ok(flag.unwrap_or(false))
        }
        Some(_) => Err(must_be("stream_options", "an object")),
    }
}

/// The model name asked for; absent or empty means the served model.
fn model(value: Option<Value>) -> Result<Option<String>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(name)) => Ok(Some(name).filter(|name| !name.is_empty())),
        Some(_) => Err(must_be("model", "a string")),
    }
}

fn messages(value: Option<Value>) -> Result<Vec<Message>, ApiError> {
    let Some(Value::Array(items)) = value else {
        return Err(must_be("messages", "an array"));
    };
    items
        .into_iter()
        .enumerate()
        .map(|(index, item)| message(index, item))
        .collect()
}

fn message(index: usize, item: Value) -> Result<Message, ApiError> {
    let Value::Object(mut fields) = item else {
        return Err(must_be(&format!("messages[{index}]"), "an object"));
    };
    let refused = REFUSED_MESSAGE_FIELDS
        .iter()
        .find(|name| fields.get(**name).is_some_and(|value| !value.is_null()));
    if let Some(name) = refused {
        return Err(ApiError::unsupported(&format!("messages[{index}].{name}")));
    }
    // Upstream reads a developer message as a system message.
    let role = match fields.get("role").and_then(Value::as_str) {
        Some("system" | "developer") => Role::System,
        Some("user") => Role::User,
        Some("assistant") => Role::Assistant,
        _ => {
            return Err(must_be(
                &format!("messages[{index}].role"),
                "system, developer, user or assistant",
            ));
        }
    };
    let content = text_content(index, fields.remove("content"))?;
    Ok(Message::new(role, content))
}

/// A message's text: a string, or text parts joined as upstream joins them.
fn text_content(index: usize, content: Option<Value>) -> Result<String, ApiError> {
    match content {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text),
        Some(Value::Array(parts)) => parts
            .into_iter()
            .enumerate()
            .map(|(position, part)| part_text(index, position, part))
            .collect(),
        Some(_) => Err(must_be(
            &format!("messages[{index}].content"),
            "a string or an array of text parts",
        )),
    }
}

fn part_text(index: usize, position: usize, part: Value) -> Result<String, ApiError> {
    let field = format!("messages[{index}].content[{position}]");
    let Value::Object(mut fields) = part else {
        return Err(must_be(&field, "an object"));
    };
    let key = match fields.get("type").and_then(Value::as_str) {
        Some("text" | "input_text" | "output_text") => "text",
        Some("refusal") => "refusal",
        _ => {
            return Err(ApiError::invalid_field(
                field.as_str(),
                format!("{field}: only text content parts are supported"),
            ));
        }
    };
    match fields.remove(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text),
        Some(_) => Err(must_be(&format!("{field}.{key}"), "a string")),
    }
}
