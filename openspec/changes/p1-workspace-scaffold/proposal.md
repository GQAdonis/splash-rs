## Why

The repository is one empty package. Phase 1 needs the crate layout of plan Section 5.3 before any crate can be written, and one place where dependency versions are declared.

## What Changes

- Replace the root package with a virtual workspace whose members are `crates/splash-protocol`, `crates/splash-engine`, `crates/splash-chat`, `crates/splash-core`, `crates/splash-api`, `bins/rustysplashd`, `bins/rustysplash` and `features`.
- Declare every third-party version once, in `[workspace.dependencies]`, equal to the pins in `versions.toml`.
- Remove `src/main.rs`.
- Update the "Current state" text in `AGENTS.md` and `README.md` to say Phase 1 is in progress.

## Capabilities

### New Capabilities

- `workspace-layout`: Scaffold the Cargo workspace.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: the owner pasting the proposed pins into `versions.toml`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
