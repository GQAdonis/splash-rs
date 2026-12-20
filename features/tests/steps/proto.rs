//! PROTO-1: the codec against upstream's golden frames.

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use serde_json::json;
use splash_features::codec::{self, RoundTrip};
use splash_features::fixtures;
use splash_features::golden::{self, GoldenFrame, Section};

use super::{receipt, world::P1World};

/// The rows of a step's table after its heading row.
fn rows(step: &Step) -> Vec<Vec<String>> {
    step.table
        .as_ref()
        .map(|table| table.rows.iter().skip(1).cloned().collect())
        .unwrap_or_default()
}

fn frames_of(world: &P1World, section: Section) -> Vec<&GoldenFrame> {
    match &world.golden {
        Some(Ok(frames)) => frames
            .iter()
            .filter(|frame| frame.section == section)
            .collect(),
        _ => Vec::new(),
    }
}

#[given("upstream's golden frame fixture")]
async fn golden_fixture(world: &mut P1World) {
    let flip = fixtures::switch_on(fixtures::SWITCH_GOLDEN_FLIP_BYTE);
    let loaded = golden::load(&fixtures::golden_fixture(), flip);
    if let Err(error) = &loaded {
        world.note(error.to_string());
    }
    world.golden = Some(loaded.map_err(|error| error.to_string()));
}

#[when("the codec decodes and re-encodes these client frames")]
async fn round_trip_client_frames(world: &mut P1World, step: &Step) {
    let outcomes: Vec<(String, RoundTrip)> = {
        let frames = frames_of(world, Section::ClientFrames);
        rows(step)
            .into_iter()
            .filter_map(|row| row.into_iter().next())
            .map(|name| {
                let outcome = frames
                    .iter()
                    .find(|frame| frame.name == name)
                    .map_or(RoundTrip::Missing, |frame| codec::round_trip(frame));
                (name, outcome)
            })
            .collect()
    };
    world.round_trips = outcomes;
}

#[when("the codec decodes every engine event frame")]
async fn decode_event_frames(world: &mut P1World) {
    let decoded = frames_of(world, Section::EngineEvents)
        .into_iter()
        .map(|frame| (frame.name.clone(), codec::event_fields(frame)))
        .collect();
    world.events = decoded;
}

#[then("every re-encoded client frame equals the fixture bytes")]
async fn client_frames_equal(world: &mut P1World) -> Result<(), String> {
    if world.round_trips.is_empty() {
        return Err(world.missing("a re-encoded client frame"));
    }
    if world.events.is_empty() || world.events.values().any(Result::is_err) {
        return Err("a golden event could not be decoded".to_owned());
    }
    let flipped: Vec<_> = world
        .round_trips
        .iter()
        .filter_map(|(_, outcome)| match outcome {
            RoundTrip::Flipped { index } => Some(*index),
            _ => None,
        })
        .collect();
    let unequal: Vec<String> = world
        .round_trips
        .iter()
        .filter(|(_, outcome)| *outcome != RoundTrip::Equal)
        .map(|(name, outcome)| format!("{name}: {outcome:?}"))
        .collect();
    if unequal.is_empty() || flipped.len() == world.round_trips.len() {
        world.observe(receipt::PROTO, !flipped.is_empty(), json!({
            "client_frames": world.round_trips.len(),
            "decoded_events": world.events.len(),
            "flipped_indices": flipped,
        }))
    } else {
        Err(format!(
            "{} of {} client frames do not equal the fixture: {}",
            unequal.len(),
            world.round_trips.len(),
            unequal.join("; ")
        ))
    }
}

#[then("every engine event frame decoded without error")]
async fn event_frames_decoded(world: &mut P1World) -> Result<(), String> {
    if world.events.is_empty() {
        return Err(world.missing("a decoded engine event frame"));
    }
    let refused: Vec<String> = world
        .events
        .iter()
        .filter_map(|(name, decoded)| {
            decoded
                .as_ref()
                .err()
                .map(|reason| format!("{name}: {reason}"))
        })
        .collect();
    if refused.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} of {} engine event frames did not decode: {}",
            refused.len(),
            world.events.len(),
            refused.join("; ")
        ))
    }
}

/// Why one expected value does not hold, or `None` where it does.
fn mismatch(world: &P1World, frame: &str, field: &str, expected: &str) -> Option<String> {
    let Some(Ok(fields)) = world.events.get(frame) else {
        return Some(format!("{frame}: not decoded"));
    };
    match fields.iter().find(|(name, _)| *name == field) {
        Some((_, actual)) if actual == expected => None,
        Some((_, actual)) => Some(format!("{frame}.{field}: expected {expected}, got {actual}")),
        None => Some(format!("{frame}.{field}: no such field")),
    }
}

#[then("the decoded events hold the values the fixture names")]
async fn event_fields_hold(world: &mut P1World, step: &Step) -> Result<(), String> {
    let expectations = rows(step);
    if world.events.is_empty() || expectations.is_empty() {
        return Err(world.missing("a decoded engine event frame"));
    }
    let mut problems: Vec<String> = expectations
        .iter()
        .filter_map(|row| match row.as_slice() {
            [frame, field, expected] => mismatch(world, frame, field, expected),
            _ => Some("a table row does not have three cells".to_owned()),
        })
        .collect();
    let unnamed = world
        .events
        .keys()
        .filter(|name| !expectations.iter().any(|row| row.first() == Some(*name)))
        .map(|name| format!("{name}: the table names no value for it"));
    problems.extend(unnamed);
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} decoded values differ from the fixture: {}",
            problems.len(),
            problems.join("; ")
        ))
    }
}
