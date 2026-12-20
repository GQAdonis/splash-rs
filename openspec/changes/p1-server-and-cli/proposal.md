## Why

The value of the phase is a process a person can start and chat with. The crates do nothing until a binary runs them.

## What Changes

- Write `rustysplashd` (the server, with a sidecar mode) and `rustysplash` (the CLI, with `serve` and `status`).

## Capabilities

### New Capabilities

- `server-binaries`: Build the server and CLI binaries.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-http-api`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
