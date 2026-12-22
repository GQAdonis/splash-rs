//! Measure token and byte offsets from native commits. Compare the same
//! spans to the pre-projection reads and the independently consumed wire.
use serde_json::{Value, json};

use super::super::observe::Request;
use super::client::Answer;
use super::{Checks, Fault, Result, TokenTable, Trial, flag, number};

const CLOSE: u32 = 248069;
const OPEN_CALL: u32 = 248058;
const END_CALL: u32 = 248059;
const INVALID: Fault = Fault::Fail("invalid reasoning boundary");
pub(super) const CONTENT: &str = "reasoning exposed as content";
pub(super) const STREAM: &str = "missing streamed reasoning";
pub(super) const ARGUMENTS: &str = "reasoning leaked into arguments";

fn decoded(table: &TokenTable, ids: &[u32]) -> Result<String> {
    String::from_utf8(table.raw(ids)?).map_err(|_| Fault::Blocked("incomplete decoded span"))
}

fn lookup(xml: &str) -> bool {
    xml.strip_prefix("<tool_call>\n<function=lookup_place>")
        .and_then(|s| s.trim().strip_suffix("</tool_call>"))
        .and_then(|s| s.trim().strip_suffix("</function>"))
        .and_then(|s| s.trim().strip_prefix("<parameter=place>"))
        .and_then(|s| s.trim().strip_suffix("</parameter>"))
        .is_some_and(|s| s.trim() == "Vale Orchard")
}

pub(super) fn observe(
    trial: Trial, request: &Request, table: &TokenTable, answer: Answer,
) -> Result<Value> {
    let tokens = request.committed()?;
    let ids = match tokens.split_last() {
        Some((248044 | 248046, rest)) => rest,
        _ => tokens.as_slice(),
    };
    let close = ids.iter().position(|&token| token == CLOSE);
    let call = ids.iter().position(|&token| token == OPEN_CALL);
    let end = ids.iter().position(|&token| token == END_CALL);
    let private_end = if trial.enabled() { close.unwrap_or(ids.len()) } else { 0 };
    let private = decoded(table, ids.get(..private_end).ok_or(INVALID)?)?;
    let visible_start = close.map_or(private_end, |at| at + 1);
    let visible_end = call.unwrap_or(ids.len());
    let raw = decoded(table, ids)?;
    let projected_input: String = request.decoded.iter().map(|(_, text)| text.as_ref()).collect();
    let mut visible = String::new();
    let mut tool = String::new();
    let mut visible_offset = None;
    let mut tool_offset = None;
    if let Some(span) = ids.get(visible_start..visible_end) {
        let text = decoded(table, span)?;
        let prefix = if close.is_some() { text.trim_start_matches('\n') } else { &text };
        let offset = private.len() + usize::from(close.is_some()) * b"</think>".len();
        visible_offset = Some(offset + text.len() - prefix.len());
        if call.is_none() || !prefix.trim().is_empty() {
            visible.push_str(prefix);
        }
        if let (Some(start), Some(last)) = (call, end) {
            tool_offset = Some(offset + text.len());
            tool = decoded(table, ids.get(start..=last).ok_or(INVALID)?)?;
            let after = decoded(table, ids.get(last + 1..).ok_or(INVALID)?)?;
            if !after.trim().is_empty() {
                visible.push_str(&after);
            }
        }
    }
    let reads = request.close_reads.iter().find_map(|&(pos, first, second)| {
        (Some(pos as usize) == close).then_some([first, second])
    });
    // The entire observed private span serves as the control fragment.
    // A coincident visible or argument value cannot prove attribution.
    let meaningful = !private.trim().is_empty();
    let unique = meaningful && !visible.contains(&private)
        && !r#"lookup_place{"place":"Vale Orchard"}"#.contains(&private);
    let in_content = unique && answer.visible.contains(&private);
    let in_arguments = unique && answer.arguments.contains(&private);
    let label = if in_content { 2 } else if meaningful && answer.reasoning == private { 1 } else { 0 };
    let exact = answer.visible == visible && answer.reasoning == private;
    let tags_hidden = [&answer.reasoning, &answer.visible, &answer.arguments, &answer.name]
        .iter().all(|text| !text.contains("</think>") && !text.contains("<think>"));
    let finish = match answer.finish.as_deref() {
        Some("tool_calls") => trial.tool(),
        Some("stop" | "length") => !trial.tool(),
        _ => false,
    };
    let boundary = json!({
        "close": close, "close_byte": close.map(|_| private.len()), "reads": reads,
        "visible_token": visible_start, "visible_byte": visible_offset,
        "tool_token": call, "tool_byte": tool_offset, "tool_end": end,
        "decoder_seen": !request.decoded.is_empty() || ids.is_empty(),
        "decoded": raw == projected_input,
        "ordered": close.is_none_or(|pos| trial.enabled() && call.is_none_or(|at| at > pos)),
        "single": [CLOSE, OPEN_CALL, END_CALL].into_iter()
            .all(|id| ids.iter().filter(|&&value| value == id).count() <= 1)
    });
    Ok(json!({
        "boundary": boundary, "private_tokens": private_end, "private_bytes": private.len(),
        "visible_bytes": visible.len(), "visible": !visible.trim().is_empty(),
        "reasoning": !answer.reasoning.trim().is_empty(), "meaningful": meaningful,
        "unique": unique, "label": label, "in_arguments": in_arguments,
        "counter": answer.count, "tags_hidden": tags_hidden, "exact": exact,
        "tool": answer.id.is_some(), "typed": answer.typed(), "xml": lookup(&tool),
        "fragments": answer.fragments, "finish": finish
    }))
}

pub(super) fn compare(row: &Value, trial: Trial, checks: &mut Checks) -> Result<()> {
    let boundary = row.get("boundary").ok_or(INVALID)?;
    let close = boundary.get("close").and_then(Value::as_u64);
    let opening = boundary.get("tool_token").and_then(Value::as_u64);
    let end = boundary.get("tool_end").and_then(Value::as_u64);
    checks.require(flag(boundary, "ordered") && flag(boundary, "single"),
        "wrong native channel order")?;
    checks.witness(flag(boundary, "decoder_seen"), "missing decoder sequence")?;
    checks.require(flag(boundary, "decoded"), "decoder disagrees with native commits")?;
    checks.require(flag(row, "tags_hidden"), "reasoning delimiter escaped")?;
    if trial.enabled() && !trial.short {
        checks.witness(close.is_some() && flag(row, "meaningful"), "missing live reasoning span")?;
        let label = if trial.streamed { STREAM } else { "lost live reasoning" };
        checks.require(flag(row, "reasoning"), label)?;
    }
    if let Some(position) = close {
        checks.witness(boundary.get("reads") == Some(&json!([4, 4])),
            "missing split decoded close")?;
        checks.require(position == number(row, "private_tokens")?
            && number(boundary, "close_byte")? == number(row, "private_bytes")?
            && number(boundary, "visible_token")? == position + 1
            && number(boundary, "visible_byte")? >= number(row, "private_bytes")? + 8,
            "wrong reasoning offsets")?;
    }
    checks.require(number(row, "label")? != 2, CONTENT)?;
    checks.require(row.get("in_arguments") == Some(&Value::Bool(false)), ARGUMENTS)?;
    checks.require(flag(row, "exact") && number(row, "counter")? == number(row, "private_tokens")?,
        "wrong reasoning attribution or count")?;
    if trial.tool() {
        checks.witness(opening.is_some() && end.is_some(), "missing live reasoning tool opening")?;
        checks.require(opening < end && number(boundary, "tool_byte")? >= number(boundary, "visible_byte")?
            && flag(row, "tool") && flag(row, "xml") && flag(row, "typed")
            && number(row, "fragments")? > 0, "wrong reasoning tool binding or value")?;
    } else {
        checks.require(opening.is_none() && end.is_none() && !flag(row, "tool"),
            "unexpected tool in reasoning answer")?;
        if !trial.short {
            checks.witness(flag(row, "visible"), "missing visible activation")?;
        }
    }
    if !trial.streamed && !trial.short && matches!(trial.name, "enabledKeep" | "reasoningTool") {
        checks.witness(flag(row, "unique") && number(row, "label")? == 1,
            "missing private-only control fragment")?;
    }
    checks.require(flag(row, "finish"), "wrong reasoning finish")
}
