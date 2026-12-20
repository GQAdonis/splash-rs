## Why

`docs/discovery/engine-protocol.md` describes protocol version 18 from an older source copy and has 7 open items. The pinned engine is version 20. Phase 1 builds `splash-protocol` from this document, and decision D2 depends on it.

## What Changes

- Rewrite the document from the source at the pinned commit.
- Mark every claim as read, measured or unverified.
- Settle the open items against the running engine and state D2 as confirmed or flipped.

## Capabilities

### New Capabilities

- `engine-protocol-record`: Rewrite the engine protocol record against the pinned engine.

### Modified Capabilities

None.

## Impact

- Documents under `docs/` only. No product code and no change under `vendor/splash`.
- Phase: `phase-0-discovery`. Depends on: `p0-engine-build`.
