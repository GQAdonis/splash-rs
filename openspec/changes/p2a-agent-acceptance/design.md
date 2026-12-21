# Demonstrate the real agent and host journeys

## Context

The operator needs evidence that the selected local provider answered the task using both tool results and accounted for the run. A provider health check cannot establish that.

## Goals and non-goals

Receive a weather answer grounded in both local results with recorded usage. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Use the pinned Cucumber and Gherkin forks for a new p2a integration target. The actual user journey must use the isolated UAR and Liter commits and real model. Use local deterministic tools and an independent oracle. Observe operations without retaining input, output or credentials. Freeze fixture identities before generation. Author executable steps only after all production work in the phase.

Use the isolated administrator MCP catalog named weather with exactly lookup_place and lookup_weather. The client advertises weather__lookup_place and weather__lookup_weather. Use a trusted local stdio fixture with explicit tool permission and separate host containment. No unapproved tools or alternate provider. The user starts the authenticated run with agent_id and input. Observe AG-UI tool completion, result success, ID and index, then agui.done.usage input_tokens, output_tokens and total_tokens. Verify both prescribed districts and temperatures across the two jobs. Keep model input, output, arguments, results and UAR history out of retained evidence.

UAR references at 06c7a0e5 include src/uar/api/routes.rs:41–48,501–520,886–894, src/mcp/registry.rs:1186–1199, src/uar/api/sse.rs:575–622,756–782 and src/uar/runtime/manager.rs:10403–10427. Use isolated storage because history may be persisted. Delete scratch history and confirm no traces remain. Client execution is an acceptance dependency only.

## Risks and trade-offs

Prior passes missed two reachable faults. Preserve negative assertion evidence and all attempts. Keep denominator, resource usage, unresolved effects and restoration receipts. A missing tool, fixture, approval or permission blocks evidence. No unit or mock substitute can earn the integration verdict.

## Evidence and rollout

Source basis — docs/splash-rs-architecture-spec-plan.md §§8–9, docs/discovery/phase-0-exit.md, KBD decisions 590–591 and the Phase 1 reflection. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.
