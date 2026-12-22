//! Start and Done are read independently of the production projection.
//! Count only the generated span, using the authenticated token table.
use serde_json::{Value, json};

use super::super::observe::Request;
use super::{
    CACHE, Checks, Fault, MISSING, REASONING, RECORD, Reference, Result, SPURIOUS,
    TIMING, TokenTable, Turn, flag, number,
};

pub(super) fn observe(
    request: &Request, table: &TokenTable, reference: &Reference, turn: Turn,
) -> Result<Value> {
    let sent = request.sent()?;
    let start = request.start()?;
    let done = request.done()?;
    let tokens = request.committed()?;
    let prompt = sent.prompt_tokens.as_slice();
    let enabled = turn == Turn::Thinking;
    let correct_prompt = if enabled {
        prompt == reference.prompt && prompt.ends_with(&[248068])
    } else {
        prompt.ends_with(&[248068, 248069])
    };
    let cap = match turn {
        Turn::Active => sent.max_output_tokens == 96,
        Turn::Inactive => sent.max_output_tokens == 1,
        _ => true,
    };
    let ids = match tokens.split_last() {
        Some((248044 | 248046, rest)) => rest,
        _ => tokens.as_slice(),
    };
    // The prompt already supplied the opening token. Neither a closing
    // delimiter nor a subsequent tool opening contributes to reasoning.
    let end = ids.iter().position(|&id| matches!(id, 248069 | 248058));
    let count = if enabled { end.unwrap_or(ids.len()) } else { 0 };
    let span = ids.get(..count).ok_or(RECORD)?;
    let private = table.raw(span)?;
    let meaningful = private.iter().any(|byte| !byte.is_ascii_whitespace());
    let boundary = !ids.contains(&248068)
        && (!enabled || end.is_some())
        && table.raw(&[248068, 248069, 248058])? == b"<think></think><tool_call>";
    Ok(json!({
        "engine_id": done.request_id, "matched": start.matched_prompt_tokens,
        "prompt": done.prompt_tokens, "completion": done.completion_tokens,
        "finish": done.reason, "reasoning": count, "meaningful": meaningful,
        "boundary": boundary, "prompt_matches": correct_prompt && prompt.len() == done.prompt_tokens as usize,
        "cap": cap, "drafted": done.drafted_tokens, "accepted": done.accepted_draft_tokens,
        "prefill_micros": done.prefill_micros, "decode_micros": done.decode_micros,
        "wall_micros": done.wall_micros
    }))
}

fn draft(
    timings: &Value, drafted: u64, accepted: u64, checks: &mut Checks,
) -> Result<()> {
    if drafted == 0 {
        checks.require(timings.get("draft_n").is_none()
            && timings.get("draft_n_accepted").is_none(), SPURIOUS)?;
    } else {
        checks.require(timings.get("draft_n").is_some()
            && timings.get("draft_n_accepted").is_some(), MISSING)?;
        checks.require(number(timings, "draft_n") == Some(drafted)
            && number(timings, "draft_n_accepted") == Some(accepted),
            "wrong wire draft counters")?;
    }
    Ok(())
}

pub(super) fn compare(
    engine: &Value, response: &Value, turn: Turn, usage: bool, checks: &mut Checks,
) -> Result<()> {
    let input = number(engine, "prompt").ok_or(RECORD)?;
    let output = number(engine, "completion").ok_or(RECORD)?;
    let cached = number(engine, "matched").ok_or(RECORD)?;
    let reasoning = number(engine, "reasoning").ok_or(RECORD)?;
    let drafted = number(engine, "drafted").ok_or(RECORD)?;
    let accepted = number(engine, "accepted").ok_or(RECORD)?;
    checks.require(flag(engine, "prompt_matches") && flag(engine, "cap")
        && input > 0 && output > 0 && cached <= input && reasoning <= output && accepted <= drafted,
        "inconsistent wire prompt or engine activity")?;
    checks.require(number(response, "finish") == number(engine, "finish")
        && matches!(number(engine, "finish"), Some(0 | 1)), "wrong native finish reason")?;
    checks.require(response.get("timings").is_some_and(Value::is_object), TIMING)?;
    let timings = response.get("timings").ok_or(RECORD)?;
    checks.require(flag(timings, "nonnegative")
        && number(timings, "prompt_n") == Some(input)
        && number(timings, "predicted_n") == Some(output)
        && ["prefill_micros", "decode_micros", "wall_micros"].iter().all(|key| {
            number(timings, key).is_some_and(|n| number(engine, key) == Some(n))
        }), "incorrect or negative finish timings")?;
    checks.require(number(timings, "cache_n") == Some(cached), "wrong timed prefix count")?;
    draft(timings, drafted, accepted, checks)?;
    if usage {
        let counts = response.get("usage").ok_or(RECORD)?;
        checks.require(number(counts, "prompt") == Some(input)
            && number(counts, "completion") == Some(output)
            && number(counts, "total") == input.checked_add(output),
            "wrong wire token totals")?;
        checks.require(number(counts, "cached") == Some(cached), CACHE)?;
        checks.require(number(counts, "reasoning") == Some(reasoning), REASONING)?;
        checks.require(flag(counts, "latency") && number(counts, "matched") == Some(cached)
            && number(counts, "prefill") == input.checked_sub(cached)
            && flag(counts, "speculation") == (drafted > 0)
            && (drafted == 0 || (number(counts, "drafted") == Some(drafted)
                && number(counts, "accepted") == Some(accepted))), "wrong wire metrics")?;
    }
    match turn {
        Turn::Cold => checks.witness(cached == 0, "missing cold prefix")?,
        Turn::Warm => checks.witness(cached > 0, "missing warm prefix activation")?,
        Turn::Thinking => {
            checks.witness(reasoning > 0 && flag(engine, "meaningful")
                && flag(engine, "boundary"), "missing counted reasoning activation")?;
            checks.require(flag(response, "reasoning"), "missing reasoning channel")?;
        }
        Turn::Active => checks.witness(drafted > 0, "missing active drafting")?,
        Turn::Inactive => checks.witness(drafted == 0, "missing inactive drafting")?,
        _ => {}
    }
    Ok(())
}
