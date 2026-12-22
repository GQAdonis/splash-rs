//! Normalize ordered chat history without exposing its contents in errors.

use serde_json::{Map, Value};
use splash_core::{CallArguments, ChatMessage, ContentPart, HistoryCall, Tool};

use super::must_be;
use crate::AdmissionState;
use crate::admission::Slot;
use crate::error::ApiError;

pub(super) fn tools(value: Option<Value>) -> Result<Vec<Tool>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items
            .into_iter()
            .map(|item| Tool::try_new(item).map_err(ApiError::from))
            .collect(),
        _ => Err(must_be("tools", "an array of function declarations")),
    }
}

pub(super) fn plain(message: &ChatMessage) -> bool {
    match message {
        ChatMessage::System { tools, .. } => tools.is_empty(),
        ChatMessage::User(parts) => parts.iter().all(|part| matches!(part, ContentPart::Text(_))),
        ChatMessage::Assistant { reasoning_content, tool_calls, .. } => {
            reasoning_content.is_none() && tool_calls.is_empty()
        }
        ChatMessage::Tool { .. } => false,
    }
}

pub(super) fn parse(value: Option<Value>, slot: &Slot) -> Result<Vec<ChatMessage>, ApiError> {
    let Some(Value::Array(items)) = value else {
        return Err(must_be("messages", "an array"));
    };
    items.into_iter().enumerate()
        .map(|(index, item)| message(index, item, slot))
        .collect()
}

fn message(index: usize, item: Value, slot: &Slot) -> Result<ChatMessage, ApiError> {
    let path = format!("messages[{index}]");
    let Value::Object(mut fields) = item else {
        return Err(must_be(&path, "an object"));
    };
    for key in ["function_call", "audio"] {
        if supplied(&fields, key) {
            return Err(ApiError::unsupported(&format!("{path}.{key}")));
        }
    }
    let role = fields.remove("role");
    let content = fields.remove("content");
    match role.as_ref().and_then(Value::as_str) {
        Some("system" | "developer") => Ok(ChatMessage::System {
            content: text(content, &format!("{path}.content"))?,
            tools: tools(fields.remove("tools"))?,
        }),
        Some("user") => Ok(ChatMessage::User(parts(index, content, slot)?)),
        Some("assistant") => {
            let reasoning = fields.remove("reasoning_content")
                .filter(|value| !value.is_null())
                .map(|value| text(Some(value), &format!("{path}.reasoning_content")))
                .transpose()?;
            let fallback = match fields.remove("reasoning") {
                Some(Value::String(text)) => Some(text),
                _ => None,
            };
            Ok(ChatMessage::assistant(
                text(content, &format!("{path}.content"))?,
                reasoning,
                fallback,
                calls(fields.remove("tool_calls"))?,
            ))
        }
        Some("tool") => {
            let Some(Value::String(tool_call_id)) = fields.remove("tool_call_id") else {
                return Err(must_be(&format!("{path}.tool_call_id"), "a string"));
            };
            Ok(ChatMessage::Tool { tool_call_id, content: parts(index, content, slot)? })
        }
        _ => Err(must_be(&format!("{path}.role"), "system, developer, user, assistant or tool")),
    }
}

fn calls(value: Option<Value>) -> Result<Vec<HistoryCall>, ApiError> {
    match value {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => items.into_iter().map(call).collect(),
        _ => Err(must_be("messages", "valid history with an array of tool calls")),
    }
}

fn call(value: Value) -> Result<HistoryCall, ApiError> {
    let invalid = || ApiError::invalid_field("messages", "invalid assistant tool call");
    let Value::Object(mut fields) = value else { return Err(invalid()) };
    if supplied(&fields, "type") && fields.get("type").and_then(Value::as_str) != Some("function") {
        return Err(invalid());
    }
    let id = match fields.remove("id") {
        None | Some(Value::Null) => None,
        Some(Value::String(id)) => Some(id),
        _ => return Err(invalid()),
    };
    let Some(Value::Object(mut function)) = fields.remove("function") else {
        return Err(invalid());
    };
    let Some(Value::String(name)) = function.remove("name") else {
        return Err(invalid());
    };
    let arguments = CallArguments::try_from(function.remove("arguments").unwrap_or(Value::Null))?;
    Ok(HistoryCall { id, name, arguments })
}

fn supplied(fields: &Map<String, Value>, key: &str) -> bool {
    fields.get(key).is_some_and(|value| !value.is_null())
}

fn text(content: Option<Value>, path: &str) -> Result<String, ApiError> {
    match content {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text),
        Some(Value::Array(items)) => items.into_iter().enumerate().map(|(i, part)| {
            let Value::Object(fields) = part else {
                return Err(must_be(path, "an array of text parts"));
            };
            part_text(fields, &format!("{path}[{i}]"))
        }).collect(),
        _ => Err(must_be(path, "a string or an array of text parts")),
    }
}

fn part_text(mut fields: Map<String, Value>, path: &str) -> Result<String, ApiError> {
    let key = match fields.get("type").and_then(Value::as_str) {
        Some("text" | "input_text" | "output_text") => "text",
        Some("refusal") => "refusal",
        _ => return Err(must_be(path, "a supported content part")),
    };
    match fields.remove(key) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(Value::String(text)) => Ok(text),
        _ => Err(must_be(&format!("{path}.{key}"), "a string")),
    }
}

fn parts(message: usize, content: Option<Value>, slot: &Slot) -> Result<Vec<ContentPart>, ApiError> {
    let path = format!("messages[{message}].content");
    let Some(Value::Array(items)) = content else {
        return Ok(vec![ContentPart::Text(text(content, &path)?)]);
    };
    items.into_iter().enumerate().map(|(part, item)| {
        let field = format!("{path}[{part}]");
        let Value::Object(mut fields) = item else {
            return Err(must_be(&field, "an object"));
        };
        match fields.get("type").and_then(Value::as_str) {
            Some("image_url" | "input_image") => {
                let url = match fields.remove("image_url") {
                    Some(Value::Object(mut image)) => image.remove("url"),
                    other => other,
                };
                let Some(Value::String(url)) = url else {
                    return Err(must_be(&field, "an inline image"));
                };
                Ok(ContentPart::Image(url))
            }
            Some("file") => pdf(fields.remove("file"), message, part, slot),
            _ => part_text(fields, &field).map(ContentPart::Text),
        }
    }).collect()
}

fn pdf(
    file: Option<Value>,
    message: usize,
    part: usize,
    slot: &Slot,
) -> Result<ContentPart, ApiError> {
    let path = format!("messages[{message}].content[{part}].file");
    let Some(Value::Object(mut file)) = file else {
        return Err(must_be(&path, "an object"));
    };
    let file_id = supplied(&file, "file_id");
    let file_url = supplied(&file, "file_url");
    if file_id || file_url {
        slot.emit(AdmissionState::FileReferenceRejected { message, part, file_id, file_url });
        return Err(ApiError::invalid_field(
            path,
            "file_id and file_url are not supported; use inline file_data",
        ));
    }
    if !matches!(file.get("filename"), None | Some(Value::Null | Value::String(_))) {
        return Err(must_be(&format!("{path}.filename"), "a string"));
    }
    let Some(Value::String(data)) = file.remove("file_data") else {
        return Err(must_be(&format!("{path}.file_data"), "a base64 PDF"));
    };
    if data.starts_with("data:") && !data.starts_with("data:application/pdf;base64,") {
        return Err(ApiError::invalid_field(path, "only application/pdf file data is supported"));
    }
    Ok(ContentPart::Pdf(data))
}
