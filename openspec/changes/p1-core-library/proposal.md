## Why

A Rust application should be able to generate text with no HTTP listener, and the server must use the same public API a host would, so that both stay honest.

## What Changes

- Write the first cut of `splash-core`: builder, Managed and Attach modes, typed event streams, cancellation, status, shutdown, the discovery record and the install cache salt.

## Capabilities

### New Capabilities

- `core-library`: Compose the public splash-core API.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-engine-supervisor` and `p1-chat-minimal`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
