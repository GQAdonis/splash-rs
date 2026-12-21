# Demonstrate the real agent and host journeys

## Why

The operator needs evidence that the selected local provider answered the task using both tool results and accounted for the run. A provider health check cannot establish that.

## What Changes

Use the pinned Cucumber and Gherkin forks for a new p2a integration target. The actual user journey must use the isolated UAR and Liter commits and real model. Use local deterministic tools and an independent oracle. Observe operations without retaining input, output or credentials. Freeze fixture identities before generation. Author executable steps only after all production work in the phase.

## Capabilities

### New Capabilities

- `agent-outcome` — Dependent local tools.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: features/**, docs/verification/**, docs/discovery/reference-transcripts/**, docs/discovery/evidence/**, Cargo.lock

Predecessor: p2a-chat-gateway. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
