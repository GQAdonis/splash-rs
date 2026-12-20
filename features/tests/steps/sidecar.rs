//! SIDE-1 and SIDE-2: a sidecar shared by local applications.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use cucumber::{then, when};
use splash_features::host::{number_field, text_field};
use splash_features::probe::{self, ConnectOutcome};

use super::world::P1World;

/// How long the connection attempt may take.
const CONNECT_LIMIT: Duration = Duration::from_secs(5);

#[then("exactly one engine process runs below the scenario's processes")]
async fn one_engine(world: &mut P1World) -> Result<(), String> {
    match world.engine_count {
        Some(1) => Ok(()),
        Some(count) => Err(format!(
            "{count} engine processes run below the scenario's processes"
        )),
        None => Err(world.missing("the scenario's process tree")),
    }
}

#[then("the host reports that it attached to the running engine")]
async fn host_attached(world: &mut P1World) -> Result<(), String> {
    let report = world
        .started
        .as_ref()
        .ok_or_else(|| world.missing("the host's start"))?;
    match text_field(report, "mode").as_deref() {
        Some("attach") => Ok(()),
        other => Err(format!(
            "the host reports the mode {other:?}; {}",
            world.notes.join("; ")
        )),
    }
}

#[then("the host's generation completed")]
async fn host_generation_completed(world: &mut P1World) -> Result<(), String> {
    let report = world
        .generated
        .as_ref()
        .ok_or_else(|| world.missing("the host's generation"))?;
    let done = number_field(report, "done_events");
    let tokens = number_field(report, "completion_tokens");
    if done == Some(1) && tokens.is_some_and(|count| count > 1) {
        Ok(())
    } else {
        Err(format!(
            "{done:?} done events with {tokens:?} completion tokens, error code {:?}",
            text_field(report, "error_code")
        ))
    }
}

#[when("a client connects to the sidecar's port on a non-loopback address of this Mac")]
async fn connect_from_outside(world: &mut P1World) {
    let Some(port) = world.server.as_ref().map(|server| server.address().port()) else {
        return;
    };
    let outcome = match probe::probe_address() {
        Ok(address) => {
            let target = SocketAddr::new(IpAddr::V4(address), port);
            Ok(probe::connect(target, CONNECT_LIMIT).await)
        }
        Err(error) => Err(error.to_string()),
    };
    world.probe = Some(outcome);
}

#[then("the connection is refused")]
async fn connection_refused(world: &mut P1World) -> Result<(), String> {
    match &world.probe {
        Some(Ok(ConnectOutcome::Refused)) => Ok(()),
        Some(Ok(outcome)) => Err(format!("the connection attempt met {outcome:?}")),
        Some(Err(reason)) => Err(reason.clone()),
        None => Err(world.missing("a connection attempt")),
    }
}
