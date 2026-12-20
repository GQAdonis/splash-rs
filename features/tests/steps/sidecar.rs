//! SIDE-1 and SIDE-2: a sidecar shared by local applications.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use cucumber::{then, when};
use serde_json::json;
use splash_features::host::{number_field, text_field};
use splash_features::probe::{self, ConnectOutcome};

use super::{library, receipt, world::P1World};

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
    let (host, engine) = library::identities(world)?;
    check_generation(world)?;
    let report = world
        .started
        .as_ref()
        .ok_or_else(|| world.missing("the host's start"))?;
    let managed = match (text_field(report, "mode").as_deref(), world.server.as_ref()) {
        (Some("attach"), Some(_)) => false,
        (Some("managed"), None) => true,
        _ => return Err("host mode and sidecar identity disagree".to_owned()),
    };
    let generation = world.generated.as_ref().ok_or_else(|| world.missing("generation"))?;
    let observation = json!({
        "host_pid": host,
        "engine_pid": engine,
        "engine_count": world.engine_count,
        "sidecar_pid": world.server.as_ref().map(|server| server.pid()),
        "mode": if managed { "managed" } else { "attach" },
        "completion_tokens": number_field(generation, "completion_tokens"),
        "done_events": number_field(generation, "done_events"),
    });
    world.observe(receipt::SIDE1, managed, observation)
}

#[then("the host's generation completed")]
async fn host_generation_completed(world: &mut P1World) -> Result<(), String> {
    check_generation(world)
}

fn check_generation(world: &P1World) -> Result<(), String> {
    let report = world
        .generated
        .as_ref()
        .ok_or_else(|| world.missing("the host's generation"))?;
    let done = number_field(report, "done_events");
    let tokens = number_field(report, "completion_tokens");
    if done == Some(1) && tokens.is_some_and(|count| count > 1)
        && number_field(report, "content_events").is_some_and(|count| count > 0)
        && number_field(report, "content_after_done") == Some(0)
        && report.get("error_code").is_some_and(serde_json::Value::is_null)
    {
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
    let Some(server) = world.server.as_ref() else { return };
    let Some(api) = world.api.as_ref() else { return };
    let announced = server.address();
    let outcome = match probe::probe_address() {
        Ok(address) => {
            let target = SocketAddr::new(IpAddr::V4(address), announced.port());
            if !announced.ip().is_loopback() || (address.is_loopback() && target != announced) {
                return world.note("sidecar and probe address mismatch");
            }
            world.loopback_probe = address.is_loopback();
            Ok(probe::connect(target, CONNECT_LIMIT).await)
        }
        Err(error) => Err(error.to_string()),
    };
    if !matches!(api.ready_status().await, Ok(200)) {
        return world.note("sidecar no longer ready after probe");
    }
    world.probe = Some(outcome);
}

#[then("the connection is refused")]
async fn connection_refused(world: &mut P1World) -> Result<(), String> {
    let server = world.server.as_ref().ok_or_else(|| world.missing("sidecar"))?;
    let connected = match &world.probe {
        Some(Ok(ConnectOutcome::Refused)) if !world.loopback_probe => false,
        Some(Ok(ConnectOutcome::Connected)) if world.loopback_probe => true,
        Some(Ok(outcome)) => return Err(format!("the connection attempt met {outcome:?}")),
        Some(Err(reason)) => return Err(reason.clone()),
        None => return Err(world.missing("a connection attempt")),
    };
    let observation = json!({
        "sidecar_pid": server.pid(), "port": server.address().port(), "ready": true,
        "loopback": world.loopback_probe, "connected": connected, "refused": !connected,
    });
    world.observe(receipt::SIDE2, connected, observation)
}
