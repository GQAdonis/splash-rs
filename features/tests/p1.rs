//! The Phase 1 behaviour scenarios.
//!
//! Run one scenario with `cargo test -p splash-features --test p1 -- --tags
//! @CHAT-1`. The process ends with 0 when every selected scenario passed and
//! with 101 when one failed, none was selected, or shutdown or cleanup failed.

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
/// Failed shutdowns and cleanup failures across scenarios.
static CLEANUP_FAILURES: AtomicUsize = AtomicUsize::new(0);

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
            let failures = world.clean_up().await;
            CLEANUP_FAILURES.fetch_add(failures, Ordering::SeqCst);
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
    let cleanup_failures = CLEANUP_FAILURES.load(Ordering::SeqCst);
    if scenarios == 0 {
        eprintln!("p1: no scenario was selected");
    }
    if cleanup_failures > 0 {
        eprintln!("p1: {cleanup_failures} shutdown or cleanup failures");
    }
    if failed || scenarios == 0 || cleanup_failures > 0 {
        std::process::exit(FAILURE_STATUS);
    }
}
