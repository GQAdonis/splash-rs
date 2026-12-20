## Why

The owner accepts only behaviour shown through the Rust service. These scenarios are that evidence, and the first speeds they record become the baseline that Phase 0 could not produce.

## What Changes

- Write the Gherkin features and step definitions for the Phase 1 set under `features/`, using the pinned cucumber and gherkin forks.
- Write a minimal host program that links `splash-core`, used by the library scenarios.
- Record the first speeds measured through the service in `docs/discovery/baseline.md`.

## Capabilities

### New Capabilities

- `phase-1-acceptance`: Write the Phase 1 behaviour scenarios and take the first baseline.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: every other Phase 1 change being complete.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
