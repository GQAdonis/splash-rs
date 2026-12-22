//! Independent wire consumer. None of these payloads leave the collection scope.
use serde_json::{Value, json};

use super::super::live::Wire;
use super::{Fault, Result};

const INVALID: Fault = Fault::Fail("invalid reasoning response");

#[derive(Default)]
pub(super) struct Answer {
    pub reasoning: String,
    pub visible: String,
    pub arguments: String,
    pub count: Option<u64>,
    pub id: Option<String>,
    pub name: String,
    pub finish: Option<String>,
    pub fragments: usize,
}

impl Answer {
    pub(super) fn read(wire: &Wire, streamed: bool) -> Result<Self> {
        let mut answer = Self::default();
        if streamed {
            let mut events = wire.events()?;
            if events.pop().is_none_or(|last| last.data.is_some()) {
                return Err(INVALID);
            }
            for event in events {
                answer.accept(&event.data.ok_or(INVALID)?, true)?;
            }
        } else {
            answer.accept(&wire.success_json()?, false)?;
        }
        if answer.finish.is_none() || answer.count.is_none() {
            return Err(INVALID);
        }
        Ok(answer)
    }

    fn accept(&mut self, frame: &Value, streamed: bool) -> Result<()> {
        if frame.get("error").is_some() || self.count.is_some() {
            return Err(INVALID);
        }
        let choices = frame.get("choices").and_then(Value::as_array).ok_or(INVALID)?;
        if streamed && choices.is_empty() && self.finish.is_some() {
            self.count = Some(reasoning_count(frame)?);
            return Ok(());
        }
        let [choice] = choices.as_slice() else { return Err(INVALID) };
        if self.finish.is_some() || choice.get("index").and_then(Value::as_u64) != Some(0) {
            return Err(INVALID);
        }
        let field = if streamed { "delta" } else { "message" };
        let message = choice.get(field).filter(|item| item.is_object()).ok_or(INVALID)?;
        if let Some(part) = message.get("reasoning_content") {
            if streamed && (!self.visible.is_empty() || self.id.is_some()) {
                return Err(Fault::Fail("late streamed reasoning"));
            }
            self.reasoning.push_str(part.as_str().ok_or(INVALID)?);
        }
        if let Some(part) = message.get("content").filter(|value| !value.is_null()) {
            self.visible.push_str(part.as_str().ok_or(INVALID)?);
        }
        if let Some(calls) = message.get("tool_calls") {
            let [entry] = calls.as_array().ok_or(INVALID)?.as_slice() else { return Err(INVALID) };
            self.call(entry, streamed)?;
        }
        if let Some(reason) = choice.get("finish_reason").filter(|value| !value.is_null()) {
            self.finish = Some(reason.as_str().ok_or(INVALID)?.to_owned());
        }
        if !streamed {
            self.count = Some(reasoning_count(frame)?);
        }
        Ok(())
    }

    fn call(&mut self, entry: &Value, streamed: bool) -> Result<()> {
        // Exactly one indexed binding. Every continuation must refer to
        // that binding, and a second header cannot replace its identity.
        if streamed && entry.get("index").and_then(Value::as_u64) != Some(0) {
            return Err(INVALID);
        }
        if let Some(id) = entry.get("id") {
            let id = id.as_str().filter(|s| !s.is_empty()).ok_or(INVALID)?;
            if self.id.is_some() || entry.get("type").and_then(Value::as_str) != Some("function") {
                return Err(INVALID);
            }
            self.id = Some(id.to_owned());
            self.name = entry.pointer("/function/name").and_then(Value::as_str)
                .ok_or(INVALID)?.to_owned();
        } else if self.id.is_none() || entry.pointer("/function/name").is_some()
            || entry.get("type").is_some()
        {
            return Err(INVALID);
        }
        if let Some(value) = entry.pointer("/function/arguments") {
            self.arguments.push_str(value.as_str().ok_or(INVALID)?);
            self.fragments += 1;
        } else if entry.get("id").is_none() {
            return Err(INVALID);
        }
        Ok(())
    }

    pub(super) fn typed(&self) -> bool {
        self.name == "lookup_place" && self.id.is_some()
            && serde_json::from_str::<Value>(&self.arguments)
                .is_ok_and(|args| args == json!({"place": "Vale Orchard"}))
    }
}

fn reasoning_count(frame: &Value) -> Result<u64> {
    frame.pointer("/usage/completion_tokens_details/reasoning_tokens")
        .and_then(Value::as_u64).ok_or(INVALID)
}
