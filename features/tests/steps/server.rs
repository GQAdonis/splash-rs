//! CHAT-1 and ENG-1: one user and the server, and the sidecar's start.

use std::cell::Cell;
use std::time::Duration;

use cucumber::{given, then, when};
use serde_json::json;
use splash_features::http::ApiClient;
use splash_features::server::{READY_LIMIT, Server, ServerKind};
use splash_features::{evidence, fixtures, procs};

use super::{receipt, world::P1World};

/// The output budget of the chat that CHAT-1 measures.
const CHAT_OUTPUT_TOKENS: u32 = 128;
/// The output budget of the stream that ENG-1 interrupts.
const INTERRUPTED_OUTPUT_TOKENS: u32 = 512;
/// The output budget of the request that follows a recovery.
const FOLLOW_UP_OUTPUT_TOKENS: u32 = 16;
/// How often the server is asked whether it recovered.
const RECOVERY_POLL: Duration = Duration::from_millis(500);

/// Starts a server and records it. A failure is noted, not raised: the
/// scenario's `Then` steps report it.
async fn start_server(world: &mut P1World, kind: ServerKind) {
    let home = match world.home_path() {
        Ok(home) => home,
        Err(error) => return world.note(error),
    };
    let mut server = match Server::start(&home, kind).await {
        Ok(server) => server,
        Err(error) => return world.note(error.to_string()),
    };
    match ApiClient::new(server.address()) {
        Ok(api) => {
            if let Err(error) = server.wait_ready(&api, READY_LIMIT).await {
                world.note(error.to_string());
            } else {
                world.api = Some(api);
            }
        }
        Err(error) => world.note(error.to_string()),
    }
    world.server = Some(server);
}

#[given("a rustysplashd that serves the installed model")]
async fn plain_server(world: &mut P1World) {
    start_server(world, ServerKind::Plain).await;
}

#[given("a rustysplashd sidecar that serves the installed model")]
async fn ready_sidecar(world: &mut P1World) {
    if fixtures::switch_on(fixtures::SWITCH_SKIP_SIDECAR) {
        return;
    }
    start_server(world, ServerKind::Sidecar).await;
}

#[given("a rustysplashd sidecar that is listening")]
async fn listening_sidecar(world: &mut P1World) {
    start_server(world, ServerKind::Sidecar).await;
}

fn chat_limit() -> u32 {
    if fixtures::switch_on(fixtures::SWITCH_CHAT_MAX_TOKENS) { 1 } else { CHAT_OUTPUT_TOKENS }
}

#[when("a client streams a chat completion")]
async fn stream_chat(world: &mut P1World) {
    let (Some(api), Some(server)) = (world.api.as_ref(), world.server.as_ref()) else {
        return;
    };
    let outcome = api.stream_chat(chat_limit(), || {}).await;
    let python = procs::python_processes_below(&[server.pid()]);
    match outcome {
        Ok(summary) => world.stream = Some(summary),
        Err(error) => world.note(error.to_string()),
    }
    match python {
        Ok(count) => world.python_below = Some(count),
        Err(error) => world.note(error.to_string()),
    }
}

#[then("the stream carries at least two content chunks")]
async fn stream_has_content(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("a streamed chat completion"))?;
    let short = stream.content_chunks < 2;
    let usage = stream.measured;
    if stream.completed() && world.python_below == Some(0)
        && (!short || (chat_limit() == 1 && usage.completion_tokens == Some(1)))
    {
        let observation = json!({
            "http_status": stream.http_status,
            "content_chunks": stream.content_chunks,
            "max_tokens": chat_limit(),
            "finish_reason": stream.finish_reason,
            "done_markers": stream.done_markers,
            "prompt_tokens": usage.prompt_tokens,
            "completion_tokens": usage.completion_tokens,
            "prefill_micros": usage.prefill_micros,
            "decode_micros": usage.decode_micros,
            "wall_micros": usage.wall_micros,
            "python_processes": world.python_below,
        });
        world.observe(receipt::CHAT, short, observation)
    } else {
        Err(format!(
            "HTTP {} with {} content chunks, error code {:?}, interruption {:?}",
            stream.http_status, stream.content_chunks, stream.error_code, stream.interruption
        ))
    }
}

#[then("the stream ends with a finish reason of stop or length")]
async fn stream_finish_reason(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("a streamed chat completion"))?;
    match stream.finish_reason.as_deref() {
        Some("stop" | "length") => Ok(()),
        other => Err(format!("the finish reason is {other:?}")),
    }
}

#[then("the stream's last event is the done marker")]
async fn stream_done_marker(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("a streamed chat completion"))?;
    if stream.done_markers == 1 && stream.events_after_done == 0 && stream.interruption.is_none() {
        Ok(())
    } else {
        Err(format!(
            "{} done markers, {} events after the first, interruption {:?}",
            stream.done_markers, stream.events_after_done, stream.interruption
        ))
    }
}

#[then("the usage reports more than one completion token")]
async fn stream_completion_tokens(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("a streamed chat completion"))?;
    match stream.measured.completion_tokens {
        Some(tokens) if tokens > 1 => Ok(()),
        other => Err(format!("the usage reports {other:?} completion tokens")),
    }
}

#[then("no process named python runs below the server")]
async fn no_python(world: &mut P1World) -> Result<(), String> {
    match world.python_below {
        Some(0) => Ok(()),
        Some(count) => Err(format!("{count} python processes run below the server")),
        None => Err(world.missing("the server's process tree")),
    }
}

#[then("the measured usage and timings are written as evidence")]
async fn write_evidence(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("a streamed chat completion"))?;
    let measured = stream.measured;
    let values = [
        measured.prompt_tokens,
        measured.completion_tokens,
        measured.prefill_micros,
        measured.decode_micros,
        measured.wall_micros,
    ];
    let present = values.iter().flatten().count();
    if present != values.len() {
        return Err(format!(
            "the stream reported {present} of {} usage and timing values",
            values.len()
        ));
    }
    let document = json!({
        "scenario": "CHAT-1",
        "model_dir": fixtures::model_dir().display().to_string(),
        "max_tokens": CHAT_OUTPUT_TOKENS,
        "content_chunks": stream.content_chunks,
        "finish_reason": stream.finish_reason,
        "prompt_tokens": measured.prompt_tokens,
        "completion_tokens": measured.completion_tokens,
        "prefill_micros": measured.prefill_micros,
        "decode_micros": measured.decode_micros,
        "wall_micros": measured.wall_micros,
    });
    evidence::write("chat-1", &document)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[when("the engine process is killed while a client streams a chat completion")]
async fn kill_engine_mid_stream(world: &mut P1World) {
    let Some(api) = world.api.as_ref() else {
        return;
    };
    let engine = match api.engine_pid().await {
        Ok(Some(engine)) => engine,
        Ok(None) => return world.note("the server's status names no engine process"),
        Err(error) => return world.note(error.to_string()),
    };
    world.recorded_pids.push(engine);
    world.original_engine = Some(engine);
    let skip = fixtures::switch_on(fixtures::SWITCH_SKIP_KILL);
    let killed: Cell<Option<Result<(), String>>> = Cell::new(None);
    let outcome = api
        .stream_chat(INTERRUPTED_OUTPUT_TOKENS, || {
            if !skip {
                killed.set(Some(
                    procs::kill_process(engine).map_err(|error| error.to_string()),
                ));
            }
        })
        .await;
    match killed.take() {
        Some(Ok(())) => world.killed_engine = Some(engine),
        Some(Err(error)) => world.note(error),
        None if skip => {}
        None => world.note("the stream carried no content, so the engine was not killed"),
    }
    match outcome {
        Ok(summary) => world.stream = Some(summary),
        Err(error) => world.note(error.to_string()),
    }
}

#[when("the client waits for the server to be ready again")]
async fn wait_ready_again(world: &mut P1World) {
    let (Some(api), Some(server)) = (world.api.as_ref(), world.server.as_mut()) else {
        return;
    };
    let deadline = tokio::time::Instant::now() + READY_LIMIT;
    let ready = loop {
        if server.exit_status().is_some() || tokio::time::Instant::now() >= deadline {
            break false;
        }
        if matches!(api.ready_status().await, Ok(200))
            && let Ok(Some(current)) = api.engine_pid().await
            && Some(current) != world.killed_engine
        {
            world.ready_engine = Some(current);
            break true;
        }
        tokio::time::sleep(RECOVERY_POLL).await;
    };
    world.ready_again = Some(ready);
}

#[when("the client sends a new chat completion")]
async fn new_completion(world: &mut P1World) {
    let Some(api) = world.api.as_ref() else {
        return;
    };
    match api.complete_chat(FOLLOW_UP_OUTPUT_TOKENS).await {
        Ok(summary) => world.completion = Some(summary),
        Err(error) => world.note(error.to_string()),
    }
}

#[then("the interrupted stream ends with the error code engine_recovering")]
async fn stream_error_code(world: &mut P1World) -> Result<(), String> {
    let stream = world
        .stream
        .as_ref()
        .ok_or_else(|| world.missing("an interrupted stream"))?;
    let original = world.original_engine.ok_or_else(|| world.missing("original engine"))?;
    let ready = world.ready_engine.ok_or_else(|| world.missing("ready engine"))?;
    let follow_up = world.completion.as_ref().ok_or_else(|| world.missing("follow-up"))?;
    let recovered = world.killed_engine == Some(original) && ready != original
        && stream.error_code.as_deref() == Some("engine_recovering");
    let uninterrupted = world.killed_engine.is_none() && ready == original && stream.completed();
    let api = world.api.as_ref().ok_or_else(|| world.missing("server client"))?;
    if !matches!(api.engine_pid().await, Ok(Some(pid)) if pid == ready) {
        return Err("ready engine PID changed during follow-up".to_owned());
    }
    if (recovered || uninterrupted)
        && stream.http_status == 200 && stream.content_chunks > 0
        && stream.interruption.is_none() && stream.malformed_events == 0
        && follow_up.http_status == 200 && follow_up.error_code.is_none()
        && follow_up.measured.completion_tokens.is_some_and(|tokens| tokens > 1)
    {
        let observation = json!({
            "original_pid": original,
            "ready_pid": ready,
            "killed_pid": world.killed_engine,
            "http_status": stream.http_status,
            "content_chunks": stream.content_chunks,
            "error_code": stream.error_code,
            "finish_reason": stream.finish_reason,
            "done_markers": stream.done_markers,
            "completion_tokens": stream.measured.completion_tokens,
            "follow_up_status": follow_up.http_status,
            "follow_up_tokens": follow_up.measured.completion_tokens,
        });
        world.observe(receipt::ENG, uninterrupted, observation)
    } else {
        Err(format!(
            "engine killed: {}; error code {:?}, {} content chunks, {} done markers, \
             finish reason {:?}, interruption {:?}; {}",
            world.killed_engine.is_some(),
            stream.error_code,
            stream.content_chunks,
            stream.done_markers,
            stream.finish_reason,
            stream.interruption,
            world.notes.join("; ")
        ))
    }
}

#[then("the server became ready again")]
async fn server_ready_again(world: &mut P1World) -> Result<(), String> {
    match world.ready_again {
        Some(true) => Ok(()),
        Some(false) => Err("the server ended or was not ready again in time".to_owned()),
        None => Err(world.missing("the server's readiness")),
    }
}

#[then("the new chat completion returns 200 with more than one completion token")]
async fn new_completion_succeeds(world: &mut P1World) -> Result<(), String> {
    let completion = world
        .completion
        .as_ref()
        .ok_or_else(|| world.missing("a new chat completion"))?;
    match (completion.http_status, completion.measured.completion_tokens) {
        (200, Some(tokens)) if tokens > 1 => Ok(()),
        (status, tokens) => Err(format!(
            "HTTP {status} with {tokens:?} completion tokens, finish reason {:?}, error code {:?}",
            completion.finish_reason, completion.error_code
        )),
    }
}
