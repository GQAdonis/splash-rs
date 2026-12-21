# Render conversations and preserve tool identity

## Why

An agent must be able to continue a conversation after calling a tool. A convincing answer could come from replaying the wrong result or leaking private reasoning.

## What Changes

Reuse the pinned MiniJinja and tokenizers path. Treat the served model, tokenizer additions, template patches, stop IDs and sampling defaults as one reviewed input. Resolve the upstream message and tool declaration rules before rendering. Share an incremental projection with whole responses, including UTF-8 boundaries, partial delimiters and buffered structured arguments. Never log the intermediate strings.

## Capabilities

### New Capabilities

- `chat-turns` — Render and replay typed tool calls and Reasoning and history separation.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: crates/splash-chat/**

Predecessor: None. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
