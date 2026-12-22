//! Exercise the host's public types. References and local results come from
//! the frozen rows. Payload-bearing objects live only through comparison.
use std::sync::Arc;
use std::time::Instant;

use futures::StreamExt;
use serde_json::{Value, json};
use splash_core::{
    CallArguments, ChatMessage, ChatOutput, ChatRequest, Completion, ContentPart, Event,
    FinishReason, FrameType, ReasoningEffort, ResponseFormat, Tool, ToolChoice,
};
use splash_protocol::ConstraintMode;
use tokio::task::spawn_blocking;

use crate::p2a::{media::pixels, observe::Request, schema::cohort_tokens::TokenTable, think};
use super::{Checks, Context, Host, INPUT, MEDIA, RECORD, Result, USAGE, WRONG, flag, put, text};

fn input(value: &Value) -> Result<ChatRequest> {
    let mut request = ChatRequest::default();
    request.model = Some(text(value, "/model")?.to_owned());
    request.sampling.temperature = Some(value.get("temperature").and_then(Value::as_f64).ok_or(INPUT)?);
    request.thinking.enable_thinking = value.get("enable_thinking").and_then(Value::as_bool);
    request.thinking.preserve_thinking = value.get("preserve_thinking").and_then(Value::as_bool);
    request.thinking.thinking_token_budget = value.get("thinking_token_budget").and_then(Value::as_i64);
    request.thinking.reasoning_effort = value.get("reasoning_effort").map(|v| {
        v.as_str().ok_or(INPUT)?.parse::<ReasoningEffort>().map_err(|_| INPUT)
    }).transpose()?;
    request.max_completion_tokens = value.get("max_completion_tokens").and_then(Value::as_i64);
    if let Some(tools) = value.get("tools") {
        for tool in tools.as_array().ok_or(INPUT)? {
            request.tools.push(Tool::try_new(tool.clone()).map_err(|_| WRONG)?);
        }
        request.tool_choice = ToolChoice::try_from(value.get("tool_choice").ok_or(INPUT)?)
            .map_err(|_| WRONG)?;
        request.parallel_tool_calls = value.get("parallel_tool_calls").and_then(Value::as_bool);
    }
    if let Some(format) = value.pointer("/response_format/json_schema") {
        request.response_format = ResponseFormat::JsonSchema {
            strict: format.get("strict").and_then(Value::as_bool).ok_or(INPUT)?,
            schema: format.get("schema").cloned().ok_or(INPUT)?,
        };
    }
    for message in value.get("messages").and_then(Value::as_array).ok_or(INPUT)? {
        let turn = match text(message, "/role")? {
            "assistant" => ChatMessage::assistant(
                text(message, "/content")?.to_owned(),
                Some(text(message, "/reasoning_content")?.to_owned()), None, Vec::new(),
            ),
            "user" => {
                let mut parts = Vec::new();
                let content = message.get("content").ok_or(INPUT)?;
                if let Some(s) = content.as_str() {
                    parts.push(ContentPart::Text(s.to_owned()));
                } else {
                    for part in content.as_array().ok_or(INPUT)? {
                        parts.push(match text(part, "/type")? {
                            "text" => ContentPart::Text(text(part, "/text")?.to_owned()),
                            "image_url" => ContentPart::Image(text(part, "/image_url/url")?.to_owned()),
                            "file" => ContentPart::Pdf(text(part, "/file/file_data")?.to_owned()),
                            _ => return Err(INPUT),
                        });
                    }
                }
                ChatMessage::User(parts)
            }
            _ => return Err(INPUT),
        };
        request.history.push(turn);
    }
    Ok(request)
}

fn fixture(index: &Value, case: &str, name: &str) -> Result<ChatRequest> {
    let rows = index.get(case).and_then(Value::as_array).ok_or(INPUT)?;
    let row = rows.iter().find(|row| row.get("id").and_then(Value::as_str) == Some(name))
        .ok_or(INPUT)?;
    input(row.get("request").ok_or(INPUT)?)
}

fn account(
    row: &mut Value, request: &Request, done: Completion, finish: FinishReason,
) -> Result<()> {
    let native = request.done()?;
    let start = request.start()?;
    let usage = done.usage;
    let timing = done.timings;
    let drafts = native.drafted_tokens > 0;
    let input = u64::from(native.prompt_tokens);
    let output = u64::from(native.completion_tokens);
    let row = row.get_mut("turns").and_then(Value::as_array_mut).ok_or(RECORD)?;
    row.push(json!({
        "native":[input, output, input + output],
        "public":[usage.prompt_tokens, usage.completion_tokens, usage.total_tokens()],
        "cached":usage.prompt_tokens_details.cached_tokens == start.matched_prompt_tokens,
        "timing": timing.wall_micros > 0 && timing.wall_micros == native.wall_micros
            && timing.prefill_micros == native.prefill_micros && timing.decode_micros == native.decode_micros
            && timing.drafted_tokens == drafts.then_some(native.drafted_tokens)
            && timing.accepted_draft_tokens == drafts.then_some(native.accepted_draft_tokens),
        "finish":done.finish_reason == finish && native.reason == 0 && !native.bounded
            && request.count(FrameType::Cancel) == 0,
    }));
    Ok(())
}

async fn complete(
    host: &Host<'_>, row: &mut Value, id: &str, input: ChatRequest, finish: FinishReason,
) -> Result<(ChatOutput, Request)> {
    let start = Instant::now();
    let output = host.api.chat(host.bind(id, input)).await.map_err(|_| WRONG)?;
    let request = host.request(id, start, Instant::now())?;
    account(row, &request, output.completion, finish)?;
    if output.completion.finish_reason != finish
        || (finish == FinishReason::Stop && !output.tool_calls.is_empty())
    {
        return Err(WRONG);
    }
    Ok((output, request))
}

async fn named(ctx: &Context, host: &Host<'_>, row: &mut Value, index: &Value) -> Result<()> {
    let mut prompt = fixture(index, "TOOL-1", "named")?;
    let (output, request) = complete(host, row, "named", prompt.clone(), FinishReason::ToolCalls).await?;
    let [call] = output.tool_calls.as_slice() else { return Err(WRONG) };
    let agent = ctx.fixtures.json("agent.json")?;
    let job = agent.pointer("/jobs/0").ok_or(INPUT)?;
    let submitted = job.get("placeInput").and_then(Value::as_object).ok_or(INPUT)?;
    if call.name != "lookup_place" || call.index != 0 || call.id.trim().is_empty()
        || &call.arguments != submitted || !output.reasoning_content.is_empty()
    {
        return Err(WRONG);
    }
    let [render] = request.renders.as_slice() else { return Err(RECORD) };
    let declaration = render.text == text(index, "/renders/single/utf8")?
        && json!(request.sent()?.prompt_tokens) == *index.pointer("/renders/single/ids").ok_or(INPUT)?;
    let result = job.get("placeOutput").ok_or(INPUT)?;
    let fact = text(result, "/district")?;
    let id = call.id.clone();
    let replay = ChatMessage::from(output);
    let ChatMessage::Assistant { tool_calls, .. } = &replay else { return Err(WRONG) };
    let [prior] = tool_calls.as_slice() else { return Err(WRONG) };
    let bound = prior.id.as_ref() == Some(&id) && prior.name == "lookup_place"
        && matches!(&prior.arguments, CallArguments::Object(args) if args == submitted);
    if !bound || !declaration {
        return Err(WRONG);
    }
    let local = serde_json::to_string(result).map_err(|_| INPUT)?;
    prompt.history.push(replay);
    prompt.history.push(ChatMessage::Tool {
        tool_call_id: id,
        content: vec![ContentPart::Text(local.clone())],
    });
    prompt.tool_choice = ToolChoice::None;
    let (answer, followup) = complete(host, row, "replay", prompt, FinishReason::Stop).await?;
    let [render] = followup.renders.as_slice() else { return Err(RECORD) };
    let ordered = render.text.split_once("<function=lookup_place>").is_some_and(|(_, tail)| {
        tail.split_once("Vale Orchard").is_some_and(|(_, after)| after.contains(&local))
    });
    put(row, "tool", json!({
        "typed":bound, "declaration":declaration, "replayed":ordered,
        "fact":answer.content.contains(fact) && answer.reasoning_content.is_empty()
    }))
}

async fn reasoning(
    ctx: &Context, host: &Host<'_>, row: &mut Value, index: &Value, table: &TokenTable,
) -> Result<()> {
    let input = fixture(index, "THINK-1", "enabledKeep")?;
    let started = Instant::now();
    let mut stream = host.api.chat_stream(host.bind("reason", input)).await.map_err(|_| WRONG)?;
    let (mut reasoning, mut visible) = (String::new(), String::new());
    let completion = loop {
        match stream.next().await.ok_or(WRONG)?.map_err(|_| WRONG)? {
            Event::Reasoning(value) if visible.is_empty() && !value.is_empty() => reasoning.push_str(&value),
            Event::Content(value) if !value.is_empty() => visible.push_str(&value),
            Event::Done(completion) => break completion,
            _ => return Err(WRONG),
        }
    };
    if stream.next().await.is_some() {
        return Err(WRONG);
    }
    let request = host.request("reason", started, Instant::now())?;
    account(row, &request, completion, FinishReason::Stop)?;
    put(row, "reason", think::host_reasoning(ctx, &request, table, visible, reasoning, completion)?)
}

async fn media(
    ctx: &Context, host: &Host<'_>, row: &mut Value, table: Arc<TokenTable>, document: bool,
) -> Result<()> {
    let (name, id) = if document {
        ("media/document-request.json", "pdf")
    } else {
        ("media/images-request.json", "images")
    };
    let reference = pixels::Reference::load(ctx, name, document)?;
    let input = input(&ctx.fixtures.json(name)?)?;
    let before = host.observer.snapshot()?.dispatches();
    let (answer, request) = complete(host, row, id, input, FinishReason::Stop).await?;
    let dispatches = host.observer.snapshot()?.dispatches().checked_sub(before).ok_or(RECORD)?;
    let effective = host.effective;
    // A local view over the actual host fields for MEDIA-1's shared grader.
    let view = json!({"choices":[{
        "message":{"content":answer.content}, "finish_reason":answer.completion.finish_reason.as_str()
    }]});
    let measured = spawn_blocking(move || {
        reference.measure(&request, &view, &table, dispatches, effective)
    }).await.map_err(|_| RECORD)??;
    put(row, id, measured)
}

pub(super) async fn collect(ctx: &Context, host: &Host<'_>, row: &mut Value) -> Result<()> {
    put(row, "turns", json!([]))?;
    let table = Arc::new(TokenTable::load().await?);
    media(ctx, host, row, table.clone(), false).await?;
    media(ctx, host, row, table.clone(), true).await?;
    let index = ctx.fixtures.json("tokenizer/index.json")?;
    named(ctx, host, row, &index).await?;
    let fixture = ctx.fixtures.json("schema.json")?;
    let schema = input(fixture.get("request").ok_or(INPUT)?)?;
    let (answer, request) = complete(host, row, "schema", schema, FinishReason::Stop).await?;
    let value: Value = serde_json::from_str(&answer.content).map_err(|_| WRONG)?;
    let tokens = request.committed()?;
    let visible = match tokens.split_last() {
        Some((248044 | 248046, rest)) => rest,
        _ => tokens.as_slice(),
    };
    let constrained = request.sent()?.constraint == ConstraintMode::TokenMask
        && request.count(FrameType::MaskRequest) > 0 && request.count(FrameType::MaskResponse) > 0;
    let allowed = fixture.pointer("/cohort/admittedObjects").and_then(Value::as_array).ok_or(INPUT)?;
    let validated = matches!(request.validation_inputs.as_slice(),
        [(_, observed)] if observed.as_ref() == answer.content);
    put(row, "schema", json!({
        "typed":allowed.contains(&value),
        "object":validated && answer.reasoning_content.is_empty()
            && request.count(FrameType::Stop) == 0 && table.raw(visible)? == answer.content.as_bytes(),
        "constrained":constrained
    }))?;
    reasoning(ctx, host, row, &index, &table).await?;
    compare(row, host.live.is_some(), &mut Checks::default())
}

pub(super) fn compare(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    let turns = row.get("turns").and_then(Value::as_array).ok_or(RECORD)?;
    checks.witness(turns.len() == 6, "missing host turns")?;
    for turn in turns {
        let native = turn.get("native").and_then(Value::as_array).ok_or(RECORD)?;
        checks.require(native.len() == 3 && native.iter().all(|v| v.as_u64().is_some_and(|n| n > 0))
            && turn.get("native") == turn.get("public"), USAGE)?;
        checks.require(flag(turn, "finish") && flag(turn, "cached") && flag(turn, "timing"),
            "host finish or timing mismatch")?;
    }
    let images = row.get("images").ok_or(RECORD)?;
    if attached {
        checks.require(images.get("spans").and_then(Value::as_array).map(Vec::len) == Some(4), MEDIA)?;
    }
    pixels::compare(images, 4, checks)?;
    pixels::compare(row.get("pdf").ok_or(RECORD)?, 2, checks)?;
    let tool = row.get("tool").ok_or(RECORD)?;
    checks.require(["declaration", "typed", "replayed", "fact"].iter().all(|key| flag(tool, key)),
        "wrong host function binding or result")?;
    let schema = row.get("schema").ok_or(RECORD)?;
    checks.require(flag(schema, "typed") && flag(schema, "constrained") && flag(schema, "object"),
        "wrong structured host answer")?;
    think::compare_host(row.get("reason").ok_or(RECORD)?, checks)
}
