## Why

The engine speaks a binary frame protocol on pipes and has no other interface. Until now the only client of it is upstream's Python server, which this project never runs.

## What Changes

- Write `splash-protocol`: the 16-byte header, the client frames Phase 1 sends, and every engine event.
- Follow `docs/discovery/engine-protocol.md` (protocol version 20, status schema 8), which was read from the pinned source.
- Check the codec against upstream's own golden frames in `vendor/splash/dev/tests/engine/protocol_golden.txt`, read in place and never copied or changed.

## Capabilities

### New Capabilities

- `engine-frame-codec`: Encode and decode the engine frame protocol.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-workspace-scaffold`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
