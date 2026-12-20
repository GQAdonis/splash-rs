//! LIB-1, LIB-2 and LIB-3: a host application that embeds the engine.

use std::path::Path;
use std::time::Duration;

use cucumber::{given, then, when};
use splash_features::host::{self, Host, flag_field, number_field, text_field};
use splash_features::server::READY_LIMIT;
use splash_features::{fixtures, procs};

use super::world::P1World;

/// How long the host gets to stream one short reply.
const GENERATE_LIMIT: Duration = Duration::from_secs(600);
/// How long the host gets to start a generation and watch it stop.
const CANCEL_LIMIT: Duration = Duration::from_secs(660);
/// How long the engine gets to end once its host is gone.
const ORPHAN_LIMIT: Duration = Duration::from_secs(30);

#[given("a Rust host program that asks for a managed engine")]
async fn managed_host(world: &mut P1World) {
    let home = match world.home_path() {
        Ok(home) => home,
        Err(error) => return world.note(error),
    };
    let binary = Path::new(env!("CARGO_BIN_EXE_p1-host"));
    let open_listener = fixtures::switch_on(fixtures::SWITCH_HOST_OPEN_LISTENER);
    let mut started = match Host::start(binary, &home, open_listener) {
        Ok(started) => started,
        Err(error) => return world.note(error.to_string()),
    };
    world.recorded_pids.push(started.pid());
    match started.report(host::REPORT_STARTED, READY_LIMIT).await {
        Ok(report) => world.started = Some(report),
        Err(error) => world.note(error.to_string()),
    }
    world.host = Some(started);
    if let Some(engine) = world.host_engine_pid() {
        world.recorded_pids.push(engine);
    }
}

/// Counts the listening sockets of `pid`, if that process exists.
fn listeners_of(world: &mut P1World, pid: u32) -> Option<usize> {
    if !procs::is_alive(pid) {
        world.note(format!("process {pid} had ended before its sockets were listed"));
        return None;
    }
    match procs::tcp_listener_count(pid) {
        Ok(count) => Some(count),
        Err(error) => {
            world.note(error.to_string());
            None
        }
    }
}

#[when("the host streams a chat completion through the library")]
async fn host_generates(world: &mut P1World) {
    if world.started.is_none() {
        return;
    }
    let Some(running) = world.host.as_mut() else {
        return;
    };
    let host_pid = running.pid();
    let outcome = match running.command(host::COMMAND_GENERATE).await {
        Ok(()) => running.report(host::REPORT_GENERATED, GENERATE_LIMIT).await,
        Err(error) => Err(error),
    };
    match outcome {
        Ok(report) => world.generated = Some(report),
        Err(error) => world.note(error.to_string()),
    }
    world.host_listeners = listeners_of(world, host_pid);
    if let Some(engine) = world.host_engine_pid() {
        world.engine_listeners = listeners_of(world, engine);
    }
    let roots: Vec<u32> = world
        .server
        .as_ref()
        .map(|server| server.pid())
        .into_iter()
        .chain([host_pid])
        .collect();
    match procs::engine_processes_below(&roots, &fixtures::engine_binary()) {
        Ok(engines) => world.engine_count = Some(engines.len()),
        Err(error) => world.note(error.to_string()),
    }
}

#[then("the host received at least one content event and then one done event")]
async fn host_events_in_order(world: &mut P1World) -> Result<(), String> {
    let report = world
        .generated
        .as_ref()
        .ok_or_else(|| world.missing("the host's generation"))?;
    let content = number_field(report, "content_events");
    let done = number_field(report, "done_events");
    let late = number_field(report, "content_after_done");
    let error = text_field(report, "error_code");
    if content.is_some_and(|count| count >= 1) && done == Some(1) && late == Some(0) && error.is_none() {
        Ok(())
    } else {
        Err(format!(
            "{content:?} content events, {done:?} done events, {late:?} content events after \
             done, error code {error:?}"
        ))
    }
}

#[then("the done event reports more than one completion token")]
async fn host_completion_tokens(world: &mut P1World) -> Result<(), String> {
    let report = world
        .generated
        .as_ref()
        .ok_or_else(|| world.missing("the host's generation"))?;
    match number_field(report, "completion_tokens") {
        Some(tokens) if tokens > 1 => Ok(()),
        other => Err(format!("the done event reports {other:?} completion tokens")),
    }
}

#[then("neither the host nor the engine listens on a TCP port")]
async fn no_listeners(world: &mut P1World) -> Result<(), String> {
    match (world.host_listeners, world.engine_listeners) {
        (Some(0), Some(0)) => Ok(()),
        (Some(host_count), Some(engine_count)) => Err(format!(
            "the host listens on {host_count} TCP sockets and the engine on {engine_count}"
        )),
        _ => Err(world.missing("the listening sockets of the host and the engine")),
    }
}

#[when("the host starts a long generation and drops its stream")]
async fn host_cancels(world: &mut P1World) {
    if world.started.is_none() {
        return;
    }
    let Some(running) = world.host.as_mut() else {
        return;
    };
    let command = if fixtures::switch_on(fixtures::SWITCH_SKIP_DROP) {
        host::COMMAND_CANCEL_KEEP
    } else {
        host::COMMAND_CANCEL
    };
    let outcome = match running.command(command).await {
        Ok(()) => running.report(host::REPORT_CANCELLED, CANCEL_LIMIT).await,
        Err(error) => Err(error),
    };
    match outcome {
        Ok(report) => world.cancelled = Some(report),
        Err(error) => world.note(error.to_string()),
    }
}

#[then("the engine holds no active request within 30 seconds of the drop")]
async fn engine_idle_after_drop(world: &mut P1World) -> Result<(), String> {
    let report = world
        .cancelled
        .as_ref()
        .ok_or_else(|| world.missing("the host's cancelled generation"))?;
    let before = number_field(report, "active_before");
    let after = number_field(report, "active_after");
    let idle = number_field(report, "idle_after_millis");
    if before.is_some_and(|count| count >= 1) && after == Some(0) && idle.is_some() {
        Ok(())
    } else {
        Err(format!(
            "stream dropped: {:?}; active requests before {before:?}, after {after:?}; idle \
             after {idle:?} ms; error code {:?}",
            flag_field(report, "dropped"),
            text_field(report, "error_code")
        ))
    }
}

#[then("the generation did not finish by itself")]
async fn generation_was_cut_short(world: &mut P1World) -> Result<(), String> {
    let report = world
        .cancelled
        .as_ref()
        .ok_or_else(|| world.missing("the host's cancelled generation"))?;
    match flag_field(report, "finished_by_itself") {
        Some(false) => Ok(()),
        other => Err(format!(
            "finished by itself: {other:?}, after {:?} content events",
            number_field(report, "content_events")
        )),
    }
}

#[when("the host process is killed")]
async fn host_is_killed(world: &mut P1World) {
    let Some(engine) = world.host_engine_pid() else {
        return world.note("the host named no engine process");
    };
    let Some(running) = world.host.as_mut() else {
        return;
    };
    if fixtures::switch_on(fixtures::SWITCH_SKIP_HOST_EXIT) {
        world.note(format!(
            "the host was not killed ({} is set)",
            fixtures::SWITCH_SKIP_HOST_EXIT
        ));
    } else if let Err(error) = running.kill().await {
        world.note(error.to_string());
    }
    world.engine_gone = Some(procs::wait_until_gone(engine, ORPHAN_LIMIT).await);
}

#[then("the engine process is gone within 30 seconds")]
async fn engine_is_gone(world: &mut P1World) -> Result<(), String> {
    match world.engine_gone {
        Some(true) => Ok(()),
        Some(false) => Err(format!(
            "the engine process still existed after {} s; {}",
            ORPHAN_LIMIT.as_secs(),
            world.notes.join("; ")
        )),
        None => Err(world.missing("the engine process")),
    }
}
