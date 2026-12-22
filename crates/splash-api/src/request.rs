//! The chat completions request body: what is read, what is refused.
//!
//! Preserve the distinction between absent and null streaming options. Keep
//! nested objects in wire order for tool declarations and replay arguments.

mod messages;

use std::collections::BTreeMap;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Map, Value};
use splash_core::{
    ChatError, ChatRequest, Conversation, ResponseFormat, SamplingOptions, ThinkingOptions,
    ToolChoice,
};

use crate::admission::Slot;
use crate::error::ApiError;

/// Top-level fields of later phases, and fields that would change what is
/// generated if they were dropped.
const REFUSED_FIELDS: &[&str] = &[
    "functions",
    "function_call",
    "reasoning",
    "thinking",
    "return_progress",
    "priority",
    "cache_salt",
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
    /// Count the whole wire declaration before converting to the public
    /// format, which need not keep metadata such as a schema name.
    pub(crate) fn response_format(&self) -> Option<&Value> {
        self.rest.get("response_format").filter(|value| !value.is_null())
    }

    /// Checks the body and turns it into a library request.
    pub(crate) fn parse(mut self, slot: &Slot) -> Result<ParsedChat, ApiError> {
        self.refuse_unserved()?;
        let stream = boolean("stream", self.stream.as_ref())?.unwrap_or(false);
        let include_usage = include_usage(self.rest.get("stream_options"))?;
        let max_completion_tokens = integer(
            "max_completion_tokens",
            self.max_completion_tokens.as_ref(),
        )?;
        let max_tokens = if max_completion_tokens.is_none() {
            integer("max_tokens", self.max_tokens.as_ref())?
        } else {
            None
        };
        let sampling = self.sampling()?;
        let deadline = timeout(self.timeout.as_ref())?;
        let response_format = self.response_format()
            .map(ResponseFormat::try_from)
            .transpose()?
            .unwrap_or_default();
        let tool_choice = self.rest.get("tool_choice")
            .map(ToolChoice::try_from)
            .transpose()?
            .unwrap_or_default();
        let mut thinking = self.thinking()?;
        let tools = messages::tools(self.rest.remove("tools"))?;
        let messages = messages::parse(self.messages, slot)?;
        // A plain text client predating reasoning controls expects visible
        // generation immediately. Rich chat retains the model's own default.
        if thinking == ThinkingOptions::default()
            && tools.is_empty()
            && response_format == ResponseFormat::Text
            && messages.iter().all(messages::plain)
        {
            thinking.enable_thinking = Some(false);
        }
        let model = model(self.model)?;
        let mut request = ChatRequest::from(Conversation {
            messages,
            tools,
            tool_choice,
            parallel_tool_calls: boolean("parallel_tool_calls", self.rest.get("parallel_tool_calls"))?,
            response_format,
            thinking,
            sampling,
            max_completion_tokens,
            max_tokens,
            stop: stops(self.rest.remove("stop"))?,
            ignore_eos: boolean("ignore_eos", self.rest.get("ignore_eos"))?.unwrap_or(false),
        });
        request.model = model;
        request.deadline = deadline;
        Ok(ParsedChat {
            request,
            stream,
            include_usage,
        })
    }

    /// Refuses the fields of later phases and the values upstream refuses.
    fn refuse_unserved(&self) -> Result<(), ApiError> {
        for name in ["pattern_match_timeout_us", "pattern_cpu_budget_us"] {
            if self.rest.contains_key(name) {
                return Err(ApiError::unsupported(name));
            }
        }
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

    fn thinking(&mut self) -> Result<ThinkingOptions, ApiError> {
        let reasoning_effort = match self.rest.get("reasoning_effort") {
            None | Some(Value::Null) => None,
            Some(Value::String(value)) => Some(value.parse()?),
            _ => return Err(must_be("reasoning_effort", "a supported effort")),
        };
        let chat_template_kwargs = match self.rest.remove("chat_template_kwargs") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(fields)) => fields,
            _ => return Err(must_be("chat_template_kwargs", "an object")),
        };
        Ok(ThinkingOptions {
            reasoning_effort,
            enable_thinking: boolean("enable_thinking", self.rest.get("enable_thinking"))?,
            preserve_thinking: boolean("preserve_thinking", self.rest.get("preserve_thinking"))?,
            thinking_token_budget: integer(
                "thinking_token_budget",
                self.rest.get("thinking_token_budget"),
            )?,
            chat_template_kwargs,
        })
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

impl From<ChatError> for ApiError {
    fn from(error: ChatError) -> Self {
        match error {
            ChatError::InvalidField { field, requirement } => must_be(field, requirement),
            ChatError::InvalidMessages { reason } => Self::invalid_field("messages", reason),
            _ => Self::internal(),
        }
    }
}

fn stops(value: Option<Value>) -> Result<Vec<String>, ApiError> {
    let invalid = || must_be("stop", "a string or an array of strings");
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::String(stop)) => Ok(vec![stop]),
        Some(Value::Array(stops)) => stops.into_iter().map(|stop| match stop {
            Value::String(text) => Ok(text),
            _ => Err(invalid()),
        }).collect(),
        _ => Err(invalid()),
    }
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
        None => Ok(false),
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
