//! Size the nonempty Chat Completions components in the compact JSON list
//! used by Splash's RequestBodyReservation. No second JSON buffer is kept.

use std::collections::BTreeMap;
use std::io::{self, Write};

use serde::Serialize;
use serde_json::{Map, Value};
use splash_core::{ChatMessage, ChatRequest, ContentPart, ToolChoice};

use crate::error::ApiError;

#[derive(Default)]
struct Counter(usize);

impl Write for Counter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = self.0.saturating_add(bytes.len());
        // The compact upstream codec also quotes Unicode line separators.
        // serde_json writes each unescaped string fragment as complete UTF-8.
        if let Ok(fragment) = std::str::from_utf8(bytes) {
            for separator in fragment.matches(['\u{85}', '\u{2028}', '\u{2029}']) {
                self.0 = self.0.saturating_add(6 - separator.len());
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) fn encoded_size(value: &impl Serialize) -> Result<usize, ApiError> {
    let mut size = Counter::default();
    serde_json::to_writer(&mut size, value).map_err(|_| ApiError::internal())?;
    Ok(size.0)
}

#[derive(Default)]
pub(crate) struct Size {
    pub(crate) json: usize,
    // Fallback for hosts that do not supply post-expansion source counts.
    pub(crate) submitted_sources: usize,
}

pub(crate) fn size(request: &ChatRequest, format: Option<usize>) -> Result<Size, ApiError> {
    let mut sources = 0_usize;
    let mut schemas = BTreeMap::new();
    let empty = Value::Object(Map::new());
    let system = request.history.iter().filter_map(|message| match message {
        ChatMessage::System { tools, .. } => Some(tools),
        _ => None,
    });
    for tool in request.tools.iter().chain(system.flatten()) {
        match &request.tool_choice {
            ToolChoice::None => continue,
            ToolChoice::Named(name) if name != tool.name() => continue,
            _ => {}
        }
        schemas.insert(tool.name(), tool.parameters().unwrap_or(&empty));
    }
    for message in &request.history {
        match message {
            ChatMessage::User(parts) | ChatMessage::Tool { content: parts, .. } => {
                for part in parts {
                    if let ContentPart::Image(data) | ContentPart::Pdf(data) = part {
                        sources = sources.saturating_add(data.len());
                    }
                }
            }
            ChatMessage::System { .. } | ChatMessage::Assistant { .. } => {}
        }
    }
    let schemas = (!schemas.is_empty()).then(|| encoded_size(&schemas)).transpose()?;
    let stops = (!request.stop.is_empty()).then(|| encoded_size(&request.stop)).transpose()?;
    let mut list = 0_usize;
    for component in [format, schemas, stops].into_iter().flatten() {
        // Two brackets for the first entry, one comma for each additional entry.
        let punctuation = if list == 0 { 2 } else { 1 };
        list = list.saturating_add(punctuation).saturating_add(component);
    }
    Ok(Size { json: list, submitted_sources: sources })
}
