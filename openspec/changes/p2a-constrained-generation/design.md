# Constrain generation against the engine vocabulary

## Context

A client consuming structured data needs valid values under concurrent generation. An HTTP success may contain truncated JSON or tokens admitted by a sibling branch.

## Goals and non-goals

Consume validated structured answers under four concurrent requests. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Outside the 50 natural completions run A, B, D, C, D once in that order using real completed nonstreaming answers and the same production matcher with operator-only settings. A succeeds at default ceilings of 50 ms elapsed per search and 10 s matching-thread CPU per validation. B reaches a tightened individual deadline with CPU remaining. C exceeds a tightened cumulative budget with every search under the individual limit. D repeats A under the preceding tight settings on the same service. Use independent monotonic search intervals and matching-thread CPU deltas within one validation. Exclude observer cost and nonmatching work. Require a live search at the B deadline and a previous sum at or below and current sum strictly above the C budget. Require at least two positive CPU contributions through the crossing, each search CPU upper bound below the entire C budget, and an independently expected next search that must never begin. Bind profiles, clock uncertainty and caps in pattern-profiles.json before adoption. For C use the six distinct 4096-letter strings in pattern-profiles.json. Measure each search independently on the matching thread. Account for clock resolution and observer error in both bounds. Never use scratch adjustments as live evidence. Trace the actual C thread CPU source, charges, sums and threshold decision independently of the validator.

Adapt cand-001, evaluating LLGuidance 1.8.0 first, and cand-002, an offline jsonschema validator. Require owner-approved pins, resolved features and independent grammar versus validator controls. Match the vocabulary, EOS, special and stop tokens against Ready. Compile bounded policies in chat. Serve keyed replies via engine and protocol with no HTTP dependency. Keep the frame reader available while bounded workers calculate masks.

Require one mask row for the initial state and one per simulated token. Key by generation and both request IDs. Reply within the native five-second budget. Each row admits at least one token, LSB first. Only commits advance persistent state. Walk speculative children on independent forward copies. Rejected or stopped paths inherit their parent mask and force nothing. Cap forced sequences per row at Ready.maskRows minus one. A stop sequence may look just like a natural stop over HTTP. Correlate raw reason, match flag and control frames.

Only the operator may lower pattern_match_timeout_us and pattern_cpu_budget_us. Resolve positive integer microseconds from defaults (50000 and 10000000 respectively), YAML, RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US and RUSTYSPLASH_PATTERN_CPU_BUDGET_US, then --pattern-match-timeout-us and --pattern-cpu-budget-us. Reject zero, negative, fractional, overflowing or above-default values at startup with exit 2 before binding. Reject either top-level client field with HTTP 400 unsupported_field before dispatch. Observe both effective values and precedence. Do not silently broaden the supported schema dialect. For the independent checker require exactly district (Juniper or Cedar) and active (boolean), with both present and no additional key. Never use the serving validator as its sole judge.

## Risks and trade-offs

Prior recall identifies the missing mask path. Rollback can contaminate sibling masks. The upstream long-prefix example overflowed a reply. A single successful structured response establishes neither branch isolation nor concurrency. Failure to observe the required mask paths blocks the claim.

## Evidence and rollout

Source basis — server/constraints.py:24–129,214–247, schema_validation.py:34–65, tool_schema.py:1404–1575, server.py:838–856 and runtime/engine/NativeRuntime.cpp:277–294. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.
