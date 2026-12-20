//! The Phase 1 behaviour scenarios.
//!
//! Run one scenario with `cargo test -p splash-features --test p1 -- --tags
//! @CHAT-1`. The process ends with 0 when every selected scenario passed and
//! with 101 when one failed, when none was selected, or when a scenario left
//! a process behind.

mod steps;

use std::sync::atomic::{AtomicUsize, Ordering};

use cucumber::event::ScenarioFinished;
use cucumber::gherkin::{Feature, Rule, Scenario};
use cucumber::{StatsWriter, World as _};
use futures::FutureExt;
use futures::future::LocalBoxFuture;

use steps::world::P1World;

/// The exit status of a failed run, as a failed Rust test target has it.
const FAILURE_STATUS: i32 = 101;

/// Scenarios that started.
static SCENARIOS: AtomicUsize = AtomicUsize::new(0);
/// Processes or scratch directories that scenarios could not clear away.
static LEFTOVERS: AtomicUsize = AtomicUsize::new(0);

fn before_scenario<'a>(
    _feature: &'a Feature,
    _rule: Option<&'a Rule>,
    _scenario: &'a Scenario,
    _world: &'a mut P1World,
) -> LocalBoxFuture<'a, ()> {
    SCENARIOS.fetch_add(1, Ordering::SeqCst);
    async {}.boxed_local()
}

fn after_scenario<'a>(
    _feature: &'a Feature,
    _rule: Option<&'a Rule>,
    _scenario: &'a Scenario,
    _finished: &'a ScenarioFinished,
    world: Option<&'a mut P1World>,
) -> LocalBoxFuture<'a, ()> {
    async move {
        if let Some(world) = world {
            let leftovers = world.clean_up().await;
            LEFTOVERS.fetch_add(leftovers, Ordering::SeqCst);
        }
    }
    .boxed_local()
}

#[tokio::main]
async fn main() {
    let writer = P1World::cucumber()
        .max_concurrent_scenarios(1)
        .fail_on_skipped()
        .before(before_scenario)
        .after(after_scenario)
        .run(concat!(env!("CARGO_MANIFEST_DIR"), "/features"))
        .await;
    let failed = StatsWriter::<P1World>::execution_has_failed(&writer);
    let scenarios = SCENARIOS.load(Ordering::SeqCst);
    let leftovers = LEFTOVERS.load(Ordering::SeqCst);
    if scenarios == 0 {
        eprintln!("p1: no scenario was selected");
    }
    if leftovers > 0 {
        eprintln!("p1: {leftovers} processes or scratch directories were left behind");
    }
    if failed || scenarios == 0 || leftovers > 0 {
        std::process::exit(FAILURE_STATUS);
    }
}
