//! Each control changes one input. Only the corresponding assertion can
//! produce its observation. The driver admits it after cleanup and final counts.

use std::env;
use std::sync::OnceLock;

use cucumber::StatsWriter;
use cucumber::event::ScenarioFinished;
use cucumber::gherkin::Scenario;
use serde_json::{Value, json};
use splash_features::{evidence, fixtures};

use super::world::P1World;

#[derive(Debug, Clone, Copy)]
pub struct Case {
    id: &'static str,
    assertion: &'static str,
    cause: &'static str,
    switch: &'static str,
}

pub const PROTO: Case = Case {
    id: "PROTO-1",
    assertion: "every re-encoded client frame equals the fixture bytes",
    cause: "flipped_byte",
    switch: fixtures::SWITCH_GOLDEN_FLIP_BYTE,
};
pub const CHAT: Case = Case {
    id: "CHAT-1",
    assertion: "the stream carries at least two content chunks",
    cause: "one_token_limit",
    switch: fixtures::SWITCH_CHAT_MAX_TOKENS,
};
pub const ENG: Case = Case {
    id: "ENG-1",
    assertion: "the interrupted stream ends with the error code engine_recovering",
    cause: "uninterrupted_stream",
    switch: fixtures::SWITCH_SKIP_KILL,
};
pub const LIB1: Case = Case {
    id: "LIB-1",
    assertion: "neither the host nor the engine listens on a TCP port",
    cause: "host_listener",
    switch: fixtures::SWITCH_HOST_OPEN_LISTENER,
};
pub const LIB2: Case = Case {
    id: "LIB-2",
    assertion: "the generation did not finish by itself",
    cause: "normal_completion",
    switch: fixtures::SWITCH_SKIP_DROP,
};
pub const LIB3: Case = Case {
    id: "LIB-3",
    assertion: "the engine process is gone within 30 seconds",
    cause: "host_retained",
    switch: fixtures::SWITCH_SKIP_HOST_EXIT,
};
pub const SIDE1: Case = Case {
    id: "SIDE-1",
    assertion: "the host reports that it attached to the running engine",
    cause: "managed_without_sidecar",
    switch: fixtures::SWITCH_SKIP_SIDECAR,
};
pub const SIDE2: Case = Case {
    id: "SIDE-2",
    assertion: "the connection is refused",
    cause: "loopback_connected",
    switch: fixtures::PROBE_ADDRESS_VARIABLE,
};

#[derive(Debug)]
pub struct Observation {
    case: Case,
    rejected: bool,
    data: Value,
}

impl P1World {
    /// Call only as the return value of the named Then step. Missing inputs
    /// and unrelated failures must return their own error without calling this.
    pub fn observe(&mut self, case: Case, rejected: bool, data: Value) -> Result<(), String> {
        self.observation = Some(Observation { case, rejected, data });
        if rejected {
            Err(case.cause.to_owned())
        } else {
            Ok(())
        }
    }
}

pub struct Command {
    run: String,
    id: String,
    case: Case,
    negative: bool,
}

impl Command {
    /// Reject conflicting switches, fixture overrides and stale receipt paths
    /// before any model can be loaded. Cargo supplies the tag after '--'.
    pub fn from_env() -> Option<Self> {
        let run = env::var("SPLASH_P1_RUN_ID").ok()?;
        let id = env::var("SPLASH_P1_COMMAND_ID").ok()?;
        let (kind, tag) = id.split_once('-')?;
        let negative = match kind {
            "scn" => false,
            "neg" => true,
            _ => return None,
        };
        let case = [PROTO, CHAT, ENG, LIB1, LIB2, LIB3, SIDE1, SIDE2]
            .into_iter()
            .find(|case| case.id.to_ascii_lowercase() == tag)?;
        let directory = fixtures::evidence_dir()?;
        let mut args = env::args_os().skip(1);
        let expected_tag = format!("@{}", case.id);
        if run.trim().is_empty()
            || !directory.is_dir()
            || directory.join("receipt.json").try_exists().ok()?
            || args.next()? != "--tags"
            || args.next()?.to_str()? != expected_tag
            || args.next().is_some()
        {
            return None;
        }
        let required = if case.id == SIDE2.id { "127.0.0.1" } else { "1" };
        if negative && env::var_os(case.switch)?.as_os_str() != required {
            return None;
        }
        for (key, _) in env::vars_os() {
            let key = key.to_string_lossy();
            if !key.starts_with("SPLASH_P1_") || (negative && key == case.switch) {
                continue;
            }
            if !matches!(
                key.as_ref(),
                "SPLASH_P1_RUN_ID" | "SPLASH_P1_COMMAND_ID" | fixtures::EVIDENCE_DIRECTORY
            ) {
                return None;
            }
        }
        if case.id != PROTO.id {
            let engine = fixtures::engine_binary();
            let metal = engine.with_file_name("splash.metallib");
            if engine.canonicalize().ok()? != engine || metal.canonicalize().ok()? != metal {
                return None;
            }
        }
        Some(Self { run, id, case, negative })
    }

    pub fn publish(&self, writer: &impl StatsWriter<P1World>, selected: usize, exit: i32) -> bool {
        let Some(receipt) = RECEIPT.get() else {
            return false;
        };
        let observed = &receipt.observation;
        if selected != 1
            || self.case.id != observed.case.id
            || self.negative != observed.rejected
            || writer.execution_has_failed() != self.negative
            || writer.failed_steps() != usize::from(self.negative)
            || writer.passed_steps() != receipt.expected_passes
            || writer.skipped_steps() != 0
            || writer.retried_steps() != 0
            || writer.parsing_errors() != 0
            || writer.hook_errors() != 0
            || writer.pending_steps() != 0
            || writer.pending_hooks() != 0
            || writer.pending_failures() != 0
        {
            return false;
        }
        let document = json!({
            "run": self.run,
            "command": self.id,
            "scenario": self.case.id,
            "assertion": self.case.assertion,
            "cause": if self.negative { self.case.cause } else { "assertion_satisfied" },
            "observations": observed.data,
            "selected": selected,
            "passed_steps": writer.passed_steps(),
            "failed_steps": writer.failed_steps(),
            "cleanup_failures": 0,
            "outcome": if self.negative { "rejected" } else { "passed" },
            "exit": exit,
        });
        evidence::write("receipt", &document).is_ok()
    }
}

struct Receipt {
    observation: Observation,
    expected_passes: usize,
}

static RECEIPT: OnceLock<Receipt> = OnceLock::new();

/// Cucumber's pinned legacy runner stops at the first failed step. Requiring
/// exactly the preceding steps to pass rules out failure at any other position.
pub fn after_cleanup(world: &mut P1World, scenario: &Scenario, finished: &ScenarioFinished) {
    let Some(observation) = world.observation.take() else {
        return;
    };
    let case = observation.case;
    if !world.notes.is_empty() || !scenario.tags.iter().any(|tag| tag == case.id) {
        return;
    }
    let Some(position) = scenario.steps.iter().position(|step| step.value == case.assertion) else {
        return;
    };
    let expected_passes = match (finished, observation.rejected) {
        (ScenarioFinished::StepPassed, false) => scenario.steps.len(),
        (ScenarioFinished::StepFailed(..), true) => position,
        _ => return,
    };
    let _ = RECEIPT.set(Receipt { observation, expected_passes });
}
