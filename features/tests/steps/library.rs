//! LIB-1, LIB-2 and LIB-3: a host application that embeds the engine.

use std::path::Path;
use std::time::Duration;

use cucumber::{given, then, when};
use serde_json::{Value, json};
use splash_features::host::{self, Host, flag_field, number_field, text_field};
use splash_features::server::READY_LIMIT;
use splash_features::{fixtures, procs};

use super::{receipt, world::P1World};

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

/// Correlate the report with the process we started before accepting any
/// observation about a child. A missing PID is never evidence of an exit.
pub(super) fn identities(world: &P1World) -> Result<(u32, u32), String> {
    let host = world.host.as_ref().ok_or_else(|| world.missing("host"))?;
    let report = world.started.as_ref().ok_or_else(|| world.missing("host report"))?;
    let engine = world.host_engine_pid().ok_or_else(|| world.missing("engine PID"))?;
    if number_field(report, "host_pid") != Some(u64::from(host.pid()))
        || engine == 0 || engine == host.pid()
    {
        return Err("invalid host or engine identity".to_owned());
    }
    Ok((host.pid(), engine))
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
    let roots: Vec<u32> = world
        .server
        .as_ref()
        .map(|server| server.pid())
        .into_iter()
        .chain([host_pid])
        .collect();
    match procs::engine_processes_below(&roots, &fixtures::engine_binary()) {
        Ok(engines) => {
            world.engine_count = Some(engines.len());
            if world.host_engine_pid().is_none_or(|pid| !engines.contains(&pid)) {
                world.note("reported engine PID missing from process tree");
            }
        }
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
    let (host, engine) = identities(world)?;
    let host_count = listeners_of(world, host);
    let engine_count = listeners_of(world, engine);
    let started = world.started.as_ref().ok_or_else(|| world.missing("host report"))?;
    let generated = world.generated.as_ref().ok_or_else(|| world.missing("generation"))?;
    let opened = flag_field(started, "listener");
    if text_field(started, "mode").as_deref() != Some("managed")
        || engine_count != Some(0)
        || !matches!((opened, host_count), (Some(false), Some(0)) | (Some(true), Some(1)))
    {
        return Err(format!("unexpected TCP listeners, host {host_count:?}, engine {engine_count:?}"));
    }
    let observation = json!({
        "host_pid": host, "engine_pid": engine,
        "host_listeners": host_count, "engine_listeners": engine_count,
        "listener_opened": opened,
        "content_events": number_field(generated, "content_events"),
        "done_events": number_field(generated, "done_events"),
        "completion_tokens": number_field(generated, "completion_tokens"),
    });
    world.observe(receipt::LIB1, host_count == Some(1), observation)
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
    let (_, pid) = identities(world)?;
    let before = report.get("before").ok_or_else(|| world.missing("pre-drop status"))?;
    let after = report.get("after").ok_or_else(|| world.missing("idle status"))?;
    let idle = number_field(report, "idle_after_millis");
    if flag_field(report, "first_content") == Some(true)
        && number_field(before, "pid") == Some(u64::from(pid))
        && number_field(after, "pid") == Some(u64::from(pid))
        && number_field(before, "active") == Some(1)
        && number_field(after, "active") == Some(0)
        && idle.is_some_and(|millis| millis <= 30_000)
    {
        Ok(())
    } else {
        Err("no same-engine transition from one active request to idle in 30 seconds".to_owned())
    }
}

fn delta(before: &Value, after: &Value, field: &str) -> Option<u64> {
    number_field(after, field)?.checked_sub(number_field(before, field)?)
}

#[then("the generation did not finish by itself")]
async fn generation_was_cut_short(world: &mut P1World) -> Result<(), String> {
    let report = world
        .cancelled
        .as_ref()
        .ok_or_else(|| world.missing("the host's cancelled generation"))?;
    let before = report.get("before").ok_or_else(|| world.missing("pre-drop counters"))?;
    let after = report.get("after").ok_or_else(|| world.missing("idle counters"))?;
    let dropped = flag_field(report, "dropped");
    let done = flag_field(report, "normal_done");
    let cancelled = delta(before, after, "cancelled");
    let completed = delta(before, after, "completed");
    if ["submitted", "failed", "timed_out"].iter().any(|name| delta(before, after, name) != Some(0)) {
        return Err("missing or changed request counters".to_owned());
    }
    let rejected = match (dropped, done, cancelled, completed) {
        (Some(true), Some(false), Some(1), Some(0)) => false,
        (Some(false), Some(true), Some(0), Some(1)) => true,
        _ => return Err(format!("unexpected counter deltas: cancelled {cancelled:?}, completed {completed:?}")),
    };
    let observation = json!({
        "before": before, "after": after, "dropped": dropped, "normal_done": done,
        "first_content": true, "idle_after_millis": number_field(report, "idle_after_millis"),
    });
    world.observe(receipt::LIB2, rejected, observation)
}

#[when("the host process is killed")]
async fn host_is_killed(world: &mut P1World) {
    let Some(engine) = world.host_engine_pid() else {
        return world.note("the host named no engine process");
    };
    let Some(running) = world.host.as_mut() else {
        return;
    };
    if !procs::is_alive(running.pid()) || !procs::is_alive(engine) {
        return world.note("the host or engine was already gone");
    }
    if !fixtures::switch_on(fixtures::SWITCH_SKIP_HOST_EXIT)
        && let Err(error) = running.kill().await
    {
        return world.note(error.to_string());
    }
    world.engine_gone = Some(procs::wait_until_gone(engine, ORPHAN_LIMIT).await);
}

#[then("the engine process is gone within 30 seconds")]
async fn engine_is_gone(world: &mut P1World) -> Result<(), String> {
    let (host, engine) = identities(world)?;
    let host_live = procs::is_alive(host);
    let engine_live = procs::is_alive(engine);
    let retained = fixtures::switch_on(fixtures::SWITCH_SKIP_HOST_EXIT);
    if world.engine_gone != Some(!retained) || engine_live != retained || host_live != retained {
        return Err("host and engine lifetimes did not match the requested action".to_owned());
    }
    if retained {
        let children = procs::engine_processes_below(&[host], &fixtures::engine_binary())
            .map_err(|error| error.to_string())?;
        if !children.contains(&engine) {
            return Err("the original host no longer owns the engine".to_owned());
        }
    }
    world.observe(receipt::LIB3, engine_live, json!({
        "host_pid": host, "engine_pid": engine, "host_live": host_live,
        "engine_live": engine_live, "deadline_seconds": ORPHAN_LIMIT.as_secs(),
    }))
}
