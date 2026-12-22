//! Read only the frozen THINK-1 rows. Preserve nested property order in the
//! request, especially the tool declarations printed by the model template.
use serde_json::{Value, json};
use splash_core::{FrameType, ReasoningEffort};

use super::super::observe::Request;
use super::{Context, Fault, Result, Trial};

const REFERENCE: Fault = Fault::Blocked("missing reviewed reasoning reference");
const INDEX: &str = "tokenizer/index.json";

pub(super) struct Inputs<'a> {
    source: &'a str,
    index: Value,
    marker: String,
}

impl<'a> Inputs<'a> {
    pub(super) fn load(ctx: &'a Context) -> Result<Self> {
        let manifest = ctx.fixtures.json("fixture-manifest.json")?;
        let marker = manifest.pointer("/cases/THINK-1/history/reasoning_content")
            .and_then(Value::as_str).ok_or(REFERENCE)?.to_owned();
        let source = std::str::from_utf8(ctx.fixtures.bytes(INDEX)?).map_err(|_| REFERENCE)?;
        Ok(Self { source, index: ctx.fixtures.json(INDEX)?, marker })
    }

    fn row(&self, trial: Trial) -> Result<&Value> {
        self.index.get("THINK-1").and_then(Value::as_array).ok_or(REFERENCE)?
            .iter().find(|row| row.get("id").and_then(Value::as_str) == Some(trial.name))
            .ok_or(REFERENCE)
    }

    pub(super) fn body(&self, trial: Trial) -> Result<Vec<u8>> {
        let row = self.row(trial)?;
        let mode = self.index.pointer("/use/modes").and_then(Value::as_array)
            .and_then(|items| items.get(usize::from(trial.streamed))).ok_or(REFERENCE)?;
        let mut expected = row.get("request").cloned().ok_or(REFERENCE)?;
        let fields = expected.as_object_mut().ok_or(REFERENCE)?;
        // serde_json::Value sorts keys in this workspace. Take the original
        // object from the authenticated file, then check the entire edited
        // object against the independently parsed row and both overlays.
        let key = format!("\"id\": \"{}\",\n      \"request\": ", trial.name);
        let (_, rest) = self.source.split_once(&key).ok_or(REFERENCE)?;
        let (raw, _) = rest.split_once(",\n      \"render\":").ok_or(REFERENCE)?;
        let mut body = raw.strip_suffix('}').ok_or(REFERENCE)?.to_owned();
        if trial.short {
            let overlay = row.get("samplerOverlay").and_then(Value::as_object).ok_or(REFERENCE)?;
            fields.extend(overlay.clone());
            let (_, tail) = rest.split_once("\"samplerOverlay\": {").ok_or(REFERENCE)?;
            let (settings, _) = tail.split_once('}').ok_or(REFERENCE)?;
            body = body.replacen("\"max_completion_tokens\": 256", settings.trim(), 1);
        }
        fields.extend(mode.as_object().ok_or(REFERENCE)?.clone());
        let suffix = serde_json::to_vec(mode).map_err(|_| REFERENCE)?;
        let mut bytes = body.into_bytes();
        bytes.push(b',');
        bytes.extend_from_slice(suffix.strip_prefix(b"{").ok_or(REFERENCE)?);
        if serde_json::from_slice::<Value>(&bytes).map_err(|_| REFERENCE)? != expected {
            return Err(REFERENCE);
        }
        Ok(bytes)
    }

    pub(super) fn render(&self, trial: Trial, request: &Request) -> Result<Value> {
        let row = self.row(trial)?;
        let key = row.get("render").and_then(Value::as_str).ok_or(REFERENCE)?;
        let reference = self.index.get("renders").and_then(|renders| renders.get(key))
            .ok_or(REFERENCE)?;
        let text = reference.get("utf8").and_then(Value::as_str).ok_or(REFERENCE)?;
        let ids: Vec<u32> = serde_json::from_value(reference.get("ids").cloned().ok_or(REFERENCE)?)
            .map_err(|_| REFERENCE)?;
        let [render] = request.renders.as_slice() else {
            return Err(Fault::Blocked("missing unique reasoning render"));
        };
        let frame = request.frames.iter().find(|frame| frame.kind == FrameType::Request)
            .ok_or(Fault::Blocked("missing reasoning dispatch"))?;
        let sent = request.sent()?;
        let enabled = trial.enabled();
        let effort = if enabled { ReasoningEffort::High } else { ReasoningEffort::None };
        // backend.py:1291–1326. The 8-token cap is reached before a 64-token
        // thinking budget could force a close. The prepared cap still exists.
        let budget = match &sent.thinking_budget {
            Some(limit) => enabled && !trial.short && limit.tokens == 64
                && limit.end == [248069] && limit.start.is_empty()
                && limit.also_ends == if trial.tool() { 248058 } else { 248069 },
            None => !enabled || trial.short,
        };
        let sampling = &sent.sampling;
        let defaults = sampling.top_p == 0.95 && sampling.min_p == 0.0
            && sampling.presence_penalty == 0.0 && sampling.frequency_penalty == 0.0
            && sampling.repetition_penalty == 1.0;
        Ok(json!({
            "before": render.at <= frame.at,
            "marker": render.text.contains(&self.marker),
            "bytes": render.text == text,
            "tokens": render.prompt.tokens == ids && sent.prompt_tokens == ids,
            "effort": render.thinking == enabled && render.effort == effort,
            "budget": budget && render.thinking_token_budget == enabled.then_some(64),
            "defaults": defaults, "temperature": sampling.temperature.to_bits(),
            "maximum": sent.max_output_tokens, "top_k": sampling.top_k,
            "seed": trial.short.then_some(sent.seed)
        }))
    }
}
