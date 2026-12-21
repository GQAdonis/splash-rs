# Serve complete and streamed Chat Completions within input limits

## Context

Local clients need accurate usage and parseable failure events. Concurrent uploads must leave enough capacity to cancel work and inspect the server.

## Goals and non-goals

Read correct token accounting and distinguish success from a failed stream. Keep the service available through large inputs, stalled peers and cancellation. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

In each complete and usage-enabled streamed set run a cold/warm pair sharing a reviewed prefix in one home, an enabled-reasoning turn, a draft-active turn and a draft-inactive turn. Require a positive warm hit, nonempty counted reasoning and both positive and zero draft activity. Correlate independent engine matched, drafted and accepted token counts by request ID. Count reasoning independently from the same committed tokens using the pinned tokenizer and reviewed prompt, opening, closing and tool boundaries.

Keep Axum confined to splash-api. Admit uploads before extracting JSON. Separate byte retention, request lifetime, connection capacity and native queue limits. Keep totals until the last consumer releases input. Render only public core events. Describe the model endpoint, usage, unsupported fields, operator settings, media restrictions and failure recovery in the operator guidance.

Preserve published 127.0.0.1 and return 403 for disallowed authority or any Origin. Require one positive length, identity encoding, JSON or application/*+json, JSON depth at most 128, and no transfer coding. Distinguish malformed 400, unsupported media 415, size 413 and capacity 503 with Retry-After. Preserve 32 default generation slots through responses and 64 additional connection slots. Confirm client-visible status at the network boundary, including rejection by the HTTP stack. Always release capacity after cancellation.

Additive error fields are the recommended compatibility policy pending owner adoption. Preserve param, prompt_tokens, limit, retry_after_seconds, engine_code and retryable where applicable. Keep message private to the requesting client. Capture finish timings independently of the optional empty-choices usage chunk. No error may become a successful completion because a terminator followed it.

## Risks and trade-offs

Phase 1 passed its scenarios before reviewers found deadline and Host defects. Slow upload and slow response controls are separate. Moving timing fields can silently break Attach. Keep the published IP allowed, public interfaces closed and Origin rejected.

## Evidence and rollout

Source basis — server/dialects/openai.py:49–169, metrics.py:353–390, server.py:84–89,438–501,654–679,1161–1195, errors.py:185–190 and decision 591. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.

## Structured validation settings

Only the operator may lower pattern_match_timeout_us and pattern_cpu_budget_us. Resolve positive integer microseconds from defaults (50000 and 10000000 respectively), YAML, RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US and RUSTYSPLASH_PATTERN_CPU_BUDGET_US, then --pattern-match-timeout-us and --pattern-cpu-budget-us. Reject zero, negative, fractional, overflowing or above-default values at startup with exit 2 before binding. Reject either top-level client field with HTTP 400 unsupported_field before dispatch. Observe both effective values and precedence. These settings govern completed output validation only. Preserve the same production path in every profile.
