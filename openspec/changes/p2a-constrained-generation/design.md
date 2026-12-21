# Constrain generation against the engine vocabulary

## Context

A client consuming structured data needs valid values under concurrent generation. An HTTP success may contain truncated JSON or tokens admitted by a sibling branch.

## Goals and non-goals

Consume validated structured answers under four concurrent requests. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Outside the 50 natural completions use three finite, independently reviewed production cases with a capped worker and a separate host watchdog. First succeed below both limits. Then reach the 50 ms timeout on one match. Finally exceed 10 s of matching thread CPU in one validation with every match below 50 ms. Use independent monotonic match intervals and per-thread CPU deltas summed only over matches within that validation. Freeze safe triggers, caps and tolerances before adoption.

Adapt cand-001, evaluating LLGuidance 1.8.0 first, and cand-002, an offline jsonschema validator. Require owner-approved pins, resolved features and independent grammar versus validator controls. Match the vocabulary, EOS, special and stop tokens against Ready. Compile bounded policies in chat. Serve keyed replies via engine and protocol with no HTTP dependency. Keep the frame reader available while bounded workers calculate masks.

Require one mask row for the initial state and one per simulated token. Key by generation and both request IDs. Reply within the native five-second budget. Each row admits at least one token, LSB first. Only commits advance persistent state. Walk speculative children on independent forward copies. Rejected or stopped paths inherit their parent mask and force nothing. Cap forced sequences per row at Ready.maskRows minus one. A stop sequence may look just like a natural stop over HTTP. Correlate raw reason, match flag and control frames.

Account for the pinned 50 ms per regex match and ten seconds cumulative matching CPU. Do not silently broaden the supported schema dialect. For the independent checker require exactly district (Juniper or Cedar) and active (boolean), with both present and no additional key. Never use the serving validator as its sole judge.

## Risks and trade-offs

Prior recall identifies the missing mask path. Rollback can contaminate sibling masks. The upstream long-prefix example overflowed a reply. A single successful structured response establishes neither branch isolation nor concurrency. Failure to observe the required mask paths blocks the claim.

## Evidence and rollout

Source basis — server/constraints.py:24–129,214–247, schema_validation.py:34–65, tool_schema.py:1404–1575, server.py:838–856 and runtime/engine/NativeRuntime.cpp:277–294. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.
