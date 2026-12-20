## Why

A user's request must survive nothing worse than an error when the engine crashes, and the engine must never be left running without its host. Upstream implements this in Python; Phase 1 needs it in Rust.

## What Changes

- Write `splash-engine`: an `Engine` trait and a process implementation that starts `splash serve-native` on pipes, waits for Ready, routes frames by request id, detects failure and restarts.
- Follow the restart rules read from the source, not the one-line summary in FR-ENG-3 (difference recorded in `docs/discovery/engine-protocol.md` section 15).

## Capabilities

### New Capabilities

- `engine-supervision`: Supervise the engine as a child process.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-engine-protocol-codec`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
