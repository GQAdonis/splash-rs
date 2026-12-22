//! Only chat fields cross the loopback boundary. Host observations, input
//! reservations, deadlines and server policy stay out of the request body.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::{
    CallArguments, ChatMessage, ChatRequest, ContentPart, Error, HistoryCall, ResponseFormat,
    Tool, ToolChoice,
};

#[derive(Serialize)]
struct WireRequest<'a> {
    model: &'a str,
    messages: Vec<Message<'a>>,
    stream: bool,
    stream_options: StreamOptions,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<&'a Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<Choice<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parallel_tool_calls: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<Format<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    enable_thinking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    preserve_thinking: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    thinking_token_budget: Option<i64>,
    #[serde(skip_serializing_if = "Map::is_empty")]
    chat_template_kwargs: Map<String, Value>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stop: Vec<String>,
    ignore_eos: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_k: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presence_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<i128>,
}

#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

#[derive(Serialize)]
#[serde(tag = "role", rename_all = "snake_case")]
enum Message<'a> {
    System {
        content: &'a str,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        tools: Vec<&'a Value>,
    },
    User { content: Vec<Part<'a>> },
    Assistant {
        content: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        reasoning_content: Option<&'a str>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<Call<'a>>,
    },
    Tool { tool_call_id: &'a str, content: Vec<Part<'a>> },
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Part<'a> {
    Text { text: &'a str },
    ImageUrl { image_url: Image<'a> },
    File { file: File<'a> },
}

#[derive(Serialize)]
struct Image<'a> {
    url: &'a str,
}

#[derive(Serialize)]
struct File<'a> {
    file_data: &'a str,
}

#[derive(Serialize)]
struct Call<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<&'a str>,
    #[serde(rename = "type")]
    kind: &'static str,
    function: Function<'a>,
}

#[derive(Serialize)]
struct Function<'a> {
    name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    arguments: Option<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Choice<'a> {
    Simple(&'static str),
    Named(Call<'a>),
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Format<'a> {
    JsonObject,
    JsonSchema { json_schema: Schema<'a> },
}

#[derive(Serialize)]
struct Schema<'a> {
    schema: &'a Value,
    strict: bool,
}

fn parts(input: &[ContentPart]) -> Vec<Part<'_>> {
    input.iter().map(|part| match part {
        ContentPart::Text(text) => Part::Text { text },
        ContentPart::Image(url) => Part::ImageUrl { image_url: Image { url } },
        ContentPart::Pdf(file_data) => Part::File { file: File { file_data } },
    }).collect()
}

fn call(input: &HistoryCall) -> Result<Call<'_>, Error> {
    let arguments = match &input.arguments {
        CallArguments::Object(object) => serde_json::to_string(object).map_err(encoding_error)?,
        CallArguments::Incomplete(text) => text.clone(),
    };
    Ok(Call {
        id: input.id.as_deref(),
        kind: "function",
        function: Function { name: &input.name, arguments: Some(arguments) },
    })
}

fn message(input: &ChatMessage) -> Result<Message<'_>, Error> {
    Ok(match input {
        ChatMessage::System { content, tools } => Message::System {
            content,
            tools: tools.iter().map(Tool::declaration).collect(),
        },
        ChatMessage::User(content) => Message::User { content: parts(content) },
        ChatMessage::Assistant { content, reasoning_content, tool_calls } => Message::Assistant {
            content,
            reasoning_content: reasoning_content.as_deref(),
            tool_calls: tool_calls.iter().map(call).collect::<Result<_, _>>()?,
        },
        ChatMessage::Tool { tool_call_id, content } => Message::Tool {
            tool_call_id,
            content: parts(content),
        },
    })
}

fn encoding_error(_: serde_json::Error) -> Error {
    Error::InvalidRequest {
        field: "messages".to_owned(),
        message: "the conversation could not be encoded".to_owned(),
    }
}

pub(super) fn encode(mut request: ChatRequest, served_model: String) -> Result<Vec<u8>, Error> {
    let _hooks = std::mem::take(&mut request.hooks);
    let model = request.model.take().unwrap_or(served_model);
    let input = request.into_conversation()?;
    let sampling = input.sampling;
    // JSON would silently turn a non-finite override into null, restoring
    // the server default instead of rejecting the same input as Managed.
    for (field, value) in [
        ("temperature", sampling.temperature),
        ("top_p", sampling.top_p),
        ("min_p", sampling.min_p),
        ("presence_penalty", sampling.presence_penalty),
        ("frequency_penalty", sampling.frequency_penalty),
        ("repetition_penalty", sampling.repetition_penalty),
    ] {
        if value.is_some_and(|n| !n.is_finite()) {
            return Err(Error::InvalidRequest {
                field: field.to_owned(),
                message: format!("{field} must be finite"),
            });
        }
    }
    let tool_choice = match &input.tool_choice {
        ToolChoice::Auto => None,
        ToolChoice::None => Some(Choice::Simple("none")),
        ToolChoice::Required => Some(Choice::Simple("required")),
        ToolChoice::Named(name) => Some(Choice::Named(Call {
            id: None,
            kind: "function",
            function: Function { name, arguments: None },
        })),
    };
    let response_format = match &input.response_format {
        ResponseFormat::Text => None,
        ResponseFormat::JsonObject => Some(Format::JsonObject),
        ResponseFormat::JsonSchema { schema, strict } => Some(Format::JsonSchema {
            json_schema: Schema { schema, strict: *strict },
        }),
    };
    let thinking = input.thinking;
    let wire = WireRequest {
        model: &model,
        messages: input.messages.iter().map(message).collect::<Result<_, _>>()?,
        stream: true,
        stream_options: StreamOptions { include_usage: true },
        tools: input.tools.iter().map(Tool::declaration).collect(),
        tool_choice,
        parallel_tool_calls: input.parallel_tool_calls,
        response_format,
        reasoning_effort: thinking.reasoning_effort.map(|effort| effort.as_str()),
        enable_thinking: thinking.enable_thinking,
        preserve_thinking: thinking.preserve_thinking,
        thinking_token_budget: thinking.thinking_token_budget,
        chat_template_kwargs: thinking.chat_template_kwargs,
        stop: input.stop,
        ignore_eos: input.ignore_eos,
        max_completion_tokens: input.max_completion_tokens.or(input.max_tokens),
        temperature: sampling.temperature,
        top_p: sampling.top_p,
        top_k: sampling.top_k,
        min_p: sampling.min_p,
        presence_penalty: sampling.presence_penalty,
        frequency_penalty: sampling.frequency_penalty,
        repetition_penalty: sampling.repetition_penalty,
        seed: sampling.seed,
    };
    serde_json::to_vec(&wire).map_err(encoding_error)
}
