# Serve complete and streamed Chat Completions within input limits

## Why

Local clients need accurate usage and parseable failure events. Concurrent uploads must leave enough capacity to cancel work and inspect the server.

## What Changes

Keep Axum confined to splash-api. Admit uploads before extracting JSON. Separate byte retention, request lifetime, connection capacity and native queue limits. Keep totals until the last consumer releases input. Render only public core events. Describe the model endpoint, usage, unsupported fields, operator settings, media restrictions and failure recovery in the operator guidance.

## Capabilities

### New Capabilities

- `chat-transport` — Finish usage and failure delivery and Bounded admission and recovery.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: crates/splash-api/**, bins/rustysplashd/**, bins/rustysplash/**, crates/splash-core/**, docs/**

Predecessor: p2a-public-hosts. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
