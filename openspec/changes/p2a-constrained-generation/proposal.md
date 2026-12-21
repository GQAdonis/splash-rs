# Constrain generation against the engine vocabulary

## Why

A client consuming structured data needs valid values under concurrent generation. An HTTP success may contain truncated JSON or tokens admitted by a sibling branch.

## What Changes

Adapt cand-001, evaluating LLGuidance 1.8.0 first, and cand-002, an offline jsonschema validator. Require owner-approved pins, resolved features and independent grammar versus validator controls. Match the vocabulary, EOS, special and stop tokens against Ready. Compile bounded policies in chat. Serve keyed replies via engine and protocol with no HTTP dependency. Keep the frame reader available while bounded workers calculate masks.

## Capabilities

### New Capabilities

- `structured-generation` — Isolated constrained answers.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**

Predecessor: p2a-chat-semantics. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
