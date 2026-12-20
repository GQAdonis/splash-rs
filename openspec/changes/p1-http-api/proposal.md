## Why

The user's tools speak the OpenAI Chat Completions API. This is the path by which a person actually chats with the model.

## What Changes

- Write `splash-api`: Axum routers for chat completions (streaming and complete), the model list, health, readiness, status and memory release.
- Call only the public `splash-core` API.

## Capabilities

### New Capabilities

- `http-api`: Serve chat completions over HTTP.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-core-library`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
