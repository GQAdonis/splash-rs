//! Replay the live pair in its actual order and return results in the
//! opposite order. Numeric slots are response-local aliases for private IDs.
use serde_json::{Value, json};

use super::wire::Turn;
use super::{Fault, INVALID, REFERENCE, Result, array, string};

pub(super) struct Reference {
    pub text: String,
    pub ids: Vec<u32>,
}

impl Reference {
    pub fn load(index: &Value, name: &str) -> Result<Self> {
        let item = index.get("renders").and_then(|renders| renders.get(name)).ok_or(REFERENCE)?;
        let text = string(item, "/utf8")?.to_owned();
        let ids = array(item, "/ids")?.iter().map(|v| {
            v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or(REFERENCE)
        }).collect::<Result<Vec<_>>>()?;
        Ok(Self { text, ids })
    }

    // The two calls and tool messages in the reviewed table are separated
    // by special tokens. Move entire segments, including their line breaks.
    fn reverse_pair(&mut self, prefix: &Self) -> Result<()> {
        let tail = self.text.strip_prefix(&prefix.text).ok_or(REFERENCE)?;
        let (first, rest) = tail.split_once("</tool_call>").ok_or(REFERENCE)?;
        let (second, tools) = rest.split_once("</tool_call>").ok_or(REFERENCE)?;
        let mut messages = tools.split("<|im_start|>");
        let initial = messages.next().ok_or(REFERENCE)?;
        let vale = messages.next().ok_or(REFERENCE)?;
        let cafe = messages.next().ok_or(REFERENCE)?;
        let assistant = messages.next().ok_or(REFERENCE)?;
        self.text = format!(
            "{}{second}</tool_call>{first}</tool_call>{initial}<|im_start|>{cafe}<|im_start|>{vale}<|im_start|>{assistant}",
            prefix.text
        );

        let tail = self.ids.strip_prefix(prefix.ids.as_slice()).ok_or(REFERENCE)?;
        let mut segments = tail.split_inclusive(|id| *id == 248059);
        let first = segments.next().ok_or(REFERENCE)?;
        let second = segments.next().ok_or(REFERENCE)?;
        let mut messages = segments.next().ok_or(REFERENCE)?
            .split_inclusive(|id| *id == 248045);
        let initial = messages.next().ok_or(REFERENCE)?;
        let vale = messages.next().ok_or(REFERENCE)?;
        let cafe = messages.next().ok_or(REFERENCE)?;
        let assistant = messages.next().ok_or(REFERENCE)?;
        self.ids = [prefix.ids.as_slice(), second, first, initial, cafe, vale, assistant].concat();
        Ok(())
    }
}

pub(super) struct Replay {
    pub request: Value,
    pub reference: Reference,
    pub ledger: Value,
}

pub(super) fn live_pair(
    index: &Value, mut request: Value, pair: &Turn, places: &[Value],
) -> Result<Replay> {
    let messages = request.get_mut("messages").and_then(Value::as_array_mut).ok_or(REFERENCE)?;
    let [_, assistant, cafe, vale] = messages.as_mut_slice() else { return Err(REFERENCE) };
    let mut calls = Vec::new();
    let mut results = Vec::new();
    let mut order = Vec::new();
    for call in &pair.calls {
        let args: Value = serde_json::from_str(&call.arguments).map_err(|_| INVALID)?;
        let place = places.iter().position(|ref_args| ref_args == &args)
            .ok_or(Fault::Fail("unexpected replay arguments"))?;
        if call.name != "lookup_place" || order.contains(&place) {
            return Err(Fault::Fail("unexpected replay function or repeated place"));
        }
        order.push(place);
        calls.push(json!({
            "id": call.id, "type": "function",
            "function": {"name": call.name, "arguments": call.arguments}
        }));
        let source = if place == 0 { &*vale } else { &*cafe };
        results.push(json!({
            "role": "tool", "tool_call_id": call.id, "content": string(source, "/content")?
        }));
    }
    let [first, second] = results.as_slice() else { return Err(INVALID) };
    let [first_slot, second_slot] = order.as_slice() else { return Err(INVALID) };
    let mut reference = Reference::load(index, "replay")?;
    if *first_slot == 1 {
        reference.reverse_pair(&Reference::load(index, "parallel")?)?;
    }
    // Derive the expected binding from the frozen place/result mapping,
    // independently of the ID selected by the actual follow-up message.
    let mut expected = Vec::new();
    let mut observed = Vec::new();
    for result in [second, first] {
        let content = string(result, "/content")?;
        let ordinal = if content == string(vale, "/content")? { 0 } else if content == string(cafe, "/content")? {
            1
        } else {
            return Err(REFERENCE);
        };
        expected.push(order.iter().position(|place| *place == ordinal).ok_or(INVALID)?);
        let id = string(result, "/tool_call_id")?;
        observed.push(pair.calls.iter().position(|call| call.id == id).ok_or(INVALID)?);
    }
    *assistant.get_mut("tool_calls").ok_or(REFERENCE)? = Value::Array(calls);
    *cafe = second.clone();
    *vale = first.clone();
    let ledger = json!({
        "places": [first_slot, second_slot], "expected": expected, "result_ids": observed
    });
    Ok(Replay { request, reference, ledger })
}
