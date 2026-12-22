//! Build the installed Qwen4 template's context. Only markup written by
//! the template may become a tokenizer control token.

use minijinja::Value;
use minijinja::value::Serde;
use serde_json::{Map, Value as Json};

use crate::prompt_tokenizer::PromptTokenizer;
use crate::template_json::to_json;
use crate::{
    CallArguments, ChatError, ChatMessage, ContentPart, HistoryCall, ModelFiles, ReasoningEffort,
    ThinkingOptions, ValidatedConversation,
};

pub(crate) fn conversation(
    model: &ModelFiles,
    input: &ValidatedConversation<'_>,
    thinking: &ThinkingOptions,
) -> Result<(String, ReasoningEffort), ChatError> {
    let effort = qwen_effort(input.enable_thinking, thinking)?;
    let tokenizer = model.prompt_tokenizer();
    let messages = history(tokenizer, input.messages())?;
    let mut context = vec![
        ("messages", Value::from(messages)),
        ("add_generation_prompt", Value::from(true)),
        ("enable_thinking", Value::from(effort != ReasoningEffort::None)),
        ("reasoning_effort", Value::from(match effort {
            ReasoningEffort::None => "off",
            _ => effort.as_str(),
        })),
    ];
    // The installed template has multiple message loops, so Splash's
    // declaration-copy patch does not apply. All declarations go in the head.
    if !input.policy.declarations().is_empty() {
        let tools: Value = input
            .policy
            .declarations()
            .iter()
            .map(|tool| quote(tokenizer, tool.declaration()))
            .collect();
        context.push(("tools", tools));
    }
    if !thinking.chat_template_kwargs.contains_key("preserve_thinking")
        && let Some(preserve) = thinking.preserve_thinking
    {
        context.push(("preserve_thinking", Value::from(preserve)));
    }
    for (key, value) in &thinking.chat_template_kwargs {
        if !matches!(key.as_str(), "enable_thinking" | "reasoning_effort") {
            context.push((key.as_str(), quote(tokenizer, value)));
        }
    }
    let text = model
        .template()
        .render_context(Value::from_pairs(context))
        .map_err(|_| ChatError::InvalidMessages {
            reason: "the chat template rejected the messages or template options",
        })?;
    Ok((text, effort))
}

/// Apply template_options and then the template keywords. The pinned Qwen4
/// template accepts low, high, xhigh and off, and defaults to high. Splash
/// retries an unsupported effort with its alias, or removes "none" when off.
fn qwen_effort(
    explicit: Option<bool>,
    options: &ThinkingOptions,
) -> Result<ReasoningEffort, ChatError> {
    use ReasoningEffort::{High, Low, Max, Medium, Minimal, XHigh};

    let requested = options.reasoning_effort;
    let enabled = explicit.or_else(|| requested.map(|effort| effort != ReasoningEffort::None));
    let invalid = ChatError::InvalidField {
        field: "chat_template_kwargs.reasoning_effort",
        requirement: "a supported effort consistent with enable_thinking",
    };
    let effort = match options.chat_template_kwargs.get("reasoning_effort") {
        None if enabled == Some(false) => ReasoningEffort::None,
        None => requested.filter(|effort| *effort != ReasoningEffort::None).unwrap_or(High),
        Some(Json::Null) => {
            if enabled == Some(false) { ReasoningEffort::None } else { High }
        }
        Some(Json::String(name)) => {
            if name == "none" && enabled != Some(false) {
                return Err(invalid);
            }
            name.parse::<ReasoningEffort>()?
        }
        _ => return Err(invalid),
    };
    if enabled.is_some_and(|switch| switch != (effort != ReasoningEffort::None)) {
        return Err(invalid);
    }
    Ok(match effort {
        Minimal => Low,
        Medium => High,
        Max => XHigh,
        other => other,
    })
}

fn history(
    tokenizer: &PromptTokenizer,
    messages: &[&ChatMessage],
) -> Result<Vec<Value>, ChatError> {
    let mut turns = Vec::with_capacity(messages.len());
    let mut leading = None::<String>;
    let mut begun = false;
    for &message in messages {
        if let ChatMessage::System { content, tools } = message {
            if content.is_empty() && !tools.is_empty() {
                continue;
            }
            if begun {
                turns.push(text_turn(tokenizer, "system", content));
            } else {
                let merged = leading.get_or_insert_with(String::new);
                if !merged.is_empty() && !content.is_empty() {
                    merged.push_str("\n\n");
                }
                merged.push_str(content);
            }
            continue;
        }
        if let Some(system) = leading.take() {
            turns.push(text_turn(tokenizer, "system", &system));
        }
        begun = true;
        match message {
            ChatMessage::System { .. } => {}
            ChatMessage::User(parts) => turns.push(Value::from_pairs([
                ("role", Value::from("user")),
                ("content", content_value(tokenizer, parts)?),
            ])),
            ChatMessage::Tool { tool_call_id, content } => turns.push(Value::from_pairs([
                ("role", Value::from("tool")),
                ("tool_call_id", Value::from(tokenizer.quote(tool_call_id))),
                ("content", content_value(tokenizer, content)?),
            ])),
            ChatMessage::Assistant { content, reasoning_content, tool_calls } => {
                assistant(tokenizer, content, reasoning_content.as_deref(), tool_calls, &mut turns)?;
            }
        }
    }
    Ok(turns)
}

fn text_turn(tokenizer: &PromptTokenizer, role: &str, content: &str) -> Value {
    Value::from_pairs([
        ("role", Value::from(role)),
        ("content", Value::from(tokenizer.quote(content))),
    ])
}

fn content_value(tokenizer: &PromptTokenizer, parts: &[ContentPart]) -> Result<Value, ChatError> {
    if let [ContentPart::Text(text)] = parts {
        return Ok(Value::from(tokenizer.quote(text)));
    }
    // Supply only the part type to the installed template. It emits the
    // vision control tags and leaves mixed tool results in arrival order.
    // No base64 payload goes through template rendering or tokenization.
    let mut sequence = Vec::new();
    let mut content = String::new();
    for part in parts {
        match part {
            ContentPart::Text(text) => content.push_str(text),
            ContentPart::Image(_) => {
                if !content.is_empty() {
                    sequence.push(Value::from(tokenizer.quote(&content)));
                    content.clear();
                }
                sequence.push(Value::from_pairs([("type", Value::from("image_url"))]));
            }
            ContentPart::Pdf(_) => return Err(ChatError::DocumentUnavailable),
        }
    }
    if sequence.is_empty() {
        return Ok(Value::from(tokenizer.quote(&content)));
    }
    if !content.is_empty() {
        sequence.push(Value::from(tokenizer.quote(&content)));
    }
    Ok(sequence.into_iter().collect())
}

/// An interrupted call is its own assistant text message. Flush previous
/// complete calls first and carry neither text nor reasoning onto later calls.
fn assistant(
    tokenizer: &PromptTokenizer,
    mut content: &str,
    mut reasoning: Option<&str>,
    calls: &[HistoryCall],
    turns: &mut Vec<Value>,
) -> Result<(), ChatError> {
    let mut group = Vec::new();
    let mut split = false;
    for call in calls {
        match &call.arguments {
            CallArguments::Object(arguments) => {
                let function = Value::from_pairs([
                    ("name", Value::from(tokenizer.quote(&call.name))),
                    ("arguments", quote_object(tokenizer, arguments)),
                ]);
                let mut fields = vec![("type", Value::from("function")), ("function", function)];
                if let Some(id) = &call.id {
                    fields.push(("id", Value::from(tokenizer.quote(id))));
                }
                group.push(Value::from_pairs(fields));
            }
            CallArguments::Incomplete(text) => {
                if !content.is_empty() || reasoning.is_some_and(|s| !s.is_empty()) || !group.is_empty() {
                    turns.push(assistant_turn(tokenizer, content, reasoning, std::mem::take(&mut group)));
                }
                let function = Value::from_pairs([
                    ("name", Value::from(&call.name)),
                    ("arguments", Value::from(text)),
                ]);
                let json = to_json(&function).map_err(|_| ChatError::InvalidMessages {
                    reason: "invalid incomplete tool history",
                })?;
                turns.push(text_turn(tokenizer, "assistant", &format!("Incomplete tool call:\n{json}")));
                split = true;
                content = "";
                reasoning = None;
            }
        }
    }
    if !split || !group.is_empty() {
        turns.push(assistant_turn(tokenizer, content, reasoning, group));
    }
    Ok(())
}

fn assistant_turn(
    tokenizer: &PromptTokenizer,
    content: &str,
    reasoning: Option<&str>,
    calls: Vec<Value>,
) -> Value {
    let mut fields = vec![
        ("role", Value::from("assistant")),
        ("content", Value::from(tokenizer.quote(content))),
    ];
    if let Some(reasoning) = reasoning {
        fields.push(("reasoning_content", Value::from(tokenizer.quote(reasoning))));
    }
    if !calls.is_empty() {
        fields.push(("tool_calls", Value::from(calls)));
    }
    Value::from_pairs(fields)
}

fn quote_object(tokenizer: &PromptTokenizer, fields: &Map<String, Json>) -> Value {
    Value::from_pairs(fields.iter().map(|(key, value)| {
        (tokenizer.quote(key), quote(tokenizer, value))
    }))
}

fn quote(tokenizer: &PromptTokenizer, value: &Json) -> Value {
    match value {
        Json::String(text) => Value::from(tokenizer.quote(text)),
        Json::Object(fields) => quote_object(tokenizer, fields),
        Json::Array(values) => values.iter().map(|value| quote(tokenizer, value)).collect(),
        Json::Null | Json::Bool(_) | Json::Number(_) => Value::from(Serde(value)),
    }
}
