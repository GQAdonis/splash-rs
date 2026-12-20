//! A minimal host application for the Phase 1 library scenarios.
//!
//! It links `splash-core`, asks for a managed engine and then obeys the
//! commands it reads from its standard input, one per line. It answers with
//! one JSON line per command on its standard output: counts, process ids and
//! state names, never text. It shuts the engine down when its input ends.
//!
//! It reads `RUSTYSPLASH_HOME`, `SPLASH_P1_ENGINE` and `SPLASH_P1_MODEL_DIR`.
//! With `--open-listener` it also holds a listening TCP socket, which the
//! negative control of LIB-1 needs.

use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use futures::StreamExt;
use serde_json::{Value, json};
use splash_core::{ChatRequest, EngineMode, Event, Message, Splash};
use splash_features::{fixtures, host, http};

/// The output budget of the short generation.
const SHORT_OUTPUT_TOKENS: i64 = 64;
/// How long the engine gets to drop a cancelled request.
const IDLE_LIMIT: Duration = Duration::from_secs(30);
/// How often the engine's active requests are read.
const IDLE_POLL: Duration = Duration::from_millis(250);

fn report(document: &Value) {
    println!("{document}");
}

#[tokio::main]
async fn main() -> ExitCode {
    let open_listener = std::env::args()
        .skip(1)
        .any(|argument| argument == host::OPEN_LISTENER_FLAG);
    let listener = if open_listener {
        TcpListener::bind("127.0.0.1:0").ok()
    } else {
        None
    };
    let Some(home) = std::env::var_os("RUSTYSPLASH_HOME").filter(|home| !home.is_empty()) else {
        report(&json!({"event": host::REPORT_FAILED, "code": "home_not_set"}));
        return ExitCode::FAILURE;
    };
    let built = Splash::builder()
        .mode(EngineMode::Managed)
        .home(home)
        .engine_binary(fixtures::engine_binary())
        .model_dir(fixtures::model_dir())
        .build()
        .await;
    let splash = match built {
        Ok(splash) => splash,
        Err(error) => {
            report(&json!({"event": host::REPORT_FAILED, "code": error.code()}));
            return ExitCode::FAILURE;
        }
    };
    report(&started(&splash, listener.is_some()).await);
    while let Some(command) = next_command().await {
        match command.as_str() {
            host::COMMAND_GENERATE => report(&generate(&splash).await),
            host::COMMAND_CANCEL => report(&cancel(&splash, false).await),
            host::COMMAND_CANCEL_KEEP => report(&cancel(&splash, true).await),
            "exit" => break,
            _ => report(&json!({"event": "unknown_command", "bytes": command.len()})),
        }
    }
    if let Err(error) = splash.try_shutdown().await {
        eprintln!("p1: host shutdown failed ({})", error.code());
        return ExitCode::FAILURE;
    }
    report(&json!({"event": host::REPORT_STOPPED}));
    drop(listener);
    ExitCode::SUCCESS
}

/// The next command line, or `None` once standard input has ended.
async fn next_command() -> Option<String> {
    let read = tokio::task::spawn_blocking(|| {
        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(bytes) if bytes > 0 => Some(line.trim().to_owned()),
            _ => None,
        }
    });
    read.await.ok().flatten()
}

async fn started(splash: &Splash, listener: bool) -> Value {
    let engine_pid = splash.status().await.ok().and_then(|status| status.engine_pid);
    json!({
        "event": host::REPORT_STARTED,
        "mode": splash.mode(),
        "host_pid": std::process::id(),
        "engine_pid": engine_pid,
        "listener": listener,
    })
}

fn request(max_tokens: Option<i64>) -> ChatRequest {
    let mut request = ChatRequest::new(vec![Message::user(http::PROMPT)]);
    request.max_tokens = max_tokens;
    request
}

/// Streams one short reply and counts its events.
async fn generate(splash: &Splash) -> Value {
    let mut content_events = 0_u64;
    let mut content_after_done = 0_u64;
    let mut done_events = 0_u64;
    let mut other_events = 0_u64;
    let mut completion_tokens = None;
    let mut finish_reason = None;
    let mut error_code = None;
    match splash.chat_stream(request(Some(SHORT_OUTPUT_TOKENS))).await {
        Err(error) => error_code = Some(error.code()),
        Ok(mut stream) => {
            while let Some(item) = stream.next().await {
                match item {
                    Ok(Event::Content(_)) if done_events > 0 => content_after_done += 1,
                    Ok(Event::Content(_)) => content_events += 1,
                    Ok(Event::Done(completion)) => {
                        done_events += 1;
                        completion_tokens = Some(completion.usage.completion_tokens);
                        finish_reason = Some(completion.finish_reason.as_str());
                    }
                    Ok(_) => other_events += 1,
                    Err(error) => error_code = Some(error.code()),
                }
            }
        }
    }
    json!({
        "event": host::REPORT_GENERATED,
        "content_events": content_events,
        "content_after_done": content_after_done,
        "done_events": done_events,
        "other_events": other_events,
        "completion_tokens": completion_tokens,
        "finish_reason": finish_reason,
        "error_code": error_code,
    })
}

async fn active_requests(splash: &Splash) -> Option<u32> {
    splash.status().await.ok().and_then(|status| status.active_requests)
}

/// Starts a generation with no output budget, waits for its first text, then
/// drops the stream (or keeps reading it, with `keep`) and watches the
/// engine's active requests.
async fn cancel(splash: &Splash, keep: bool) -> Value {
    let mut stream = match splash.chat_stream(request(None)).await {
        Ok(stream) => stream,
        Err(error) => {
            return json!({"event": host::REPORT_CANCELLED, "error_code": error.code()});
        }
    };
    let mut content_events = 0_u64;
    let mut ended = false;
    while content_events == 0 && !ended {
        match stream.next().await {
            Some(Ok(Event::Content(_))) => content_events += 1,
            _ => ended = true,
        }
    }
    let active_before = active_requests(splash).await;
    let finished = Arc::new(AtomicBool::new(ended));
    let reader = if keep && !ended {
        let finished = Arc::clone(&finished);
        Some(tokio::spawn(async move {
            while stream.next().await.is_some() {}
            finished.store(true, Ordering::SeqCst);
        }))
    } else {
        drop(stream);
        None
    };
    let dropped_at = Instant::now();
    let mut active_after = None;
    let mut idle_after_millis = None;
    while dropped_at.elapsed() < IDLE_LIMIT {
        active_after = active_requests(splash).await;
        if active_after == Some(0) {
            idle_after_millis = u64::try_from(dropped_at.elapsed().as_millis()).ok();
            break;
        }
        tokio::time::sleep(IDLE_POLL).await;
    }
    if let Some(reader) = reader {
        reader.abort();
    }
    json!({
        "event": host::REPORT_CANCELLED,
        "dropped": !keep,
        "content_events": content_events,
        "active_before": active_before,
        "active_after": active_after,
        "idle_after_millis": idle_after_millis,
        "finished_by_itself": finished.load(Ordering::SeqCst),
        "error_code": Value::Null,
    })
}
