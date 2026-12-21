# Expose the same chat journey in both host modes

## Why

A host changing from Managed to Attach must retain call identity, results and error handling while the existing daemon stays usable.

## What Changes

Keep public chat and completion events transport independent. Map the same rich request through local generation or the existing loopback client. In Attach retain finish timings before optional usage, process errors before termination and enforce call identities and end conditions. Preserve the existing text-only path, one engine per home and explicit or adjacent engine lookup.

## Capabilities

### New Capabilities

- `host-chat` — Equivalent public chat results.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: crates/splash-core/**, crates/splash-engine/**, crates/splash-chat/**

Predecessor: p2a-inline-media. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
