# Expose the same chat journey in both host modes

## Context

A host changing from Managed to Attach must retain call identity, results and error handling while the existing daemon stays usable.

## Goals and non-goals

Change between Managed and Attach while preserving tool identity, accounting and ownership. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Keep public chat and completion events transport independent. Map the same rich request through local generation or the existing loopback client. In Attach retain finish timings before optional usage, process errors before termination and enforce call identities and end conditions. Preserve the existing text-only path, one engine per home and explicit or adjacent engine lookup.

Run the same named lookup through a local owner first and a separate attached host second, sequentially on this Mac. Require no HTTP listener for Managed alone. Compare argument types, result linkage and usage consistency, leaving timings and IDs run-local. Saturate the real admission queue without raising client priority. Preserve server salt on every request, combine any allowed client salt, and reject any escalation. Check control-call deadlines and cancellation while a consumer stalls.

## Risks and trade-offs

The prior phase missed a setup-time deadline and discovery mismatch. Preserve the shared preparation-to-terminal deadline and published loopback address. A second model load, a missing final event, or shutting down the other host is a material failure.

## Evidence and rollout

Source basis — docs/splash-rs-architecture-spec-plan.md §7.11 FR-LIB-2, crates/splash-core/src/types.rs:23–215, sse.rs:66–104,159–193 and attach.rs:22–79. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.
