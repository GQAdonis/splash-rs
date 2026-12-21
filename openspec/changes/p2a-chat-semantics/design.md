# Render conversations and preserve tool identity

## Context

An agent must be able to continue a conversation after calling a tool. A convincing answer could come from replaying the wrong result or leaking private reasoning.

## Goals and non-goals

Execute the intended function with the right typed arguments and return its result to the right call. Display visible answers without confusing them with reasoning or tool arguments. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Use independent parallel lookup_place calls for Vale Orchard and Café Orchard. On the live stream let the client read through C3 of the literal UTF-8 é and resume at A9 on its next read, without altering bytes or call order. An independent byte observer correlates both reads with the call index and the separately frozen parallel pair.

Reuse the pinned MiniJinja and tokenizers path. Treat the served model, tokenizer additions, template patches, stop IDs and sampling defaults as one reviewed input. Resolve the upstream message and tool declaration rules before rendering. Share an incremental projection with whole responses, including UTF-8 boundaries, partial delimiters and buffered structured arguments. Never log the intermediate strings.

Case TOOL-1 uses the temperature-zero weather exchange. Include a separate parallel pair of independent place requests so the second does not depend on the first. Correlate fragment indexes and IDs within an exchange. Never compare random IDs across runs. Reject duplicate, missing and conflicting identifiers in the consumer. Keep incomplete argument fragments out of executable results.

For THINK-1 compare explicit enable and preserve flags against the selected model's actual template. Test top-level and template conflict before generation. Check explicit enablement versus effort, supported budget behavior, top_k −1, signed seed conversion and max_completion_tokens precedence against server/frontend.py. Do not infer parity from matching token counts alone.

## Risks and trade-offs

The assessment recalled that a text event cannot carry call identity. A content-only fallback silently loses parallel calls. Reject conflicting controls before dispatch and distinguish incomplete calls from executable ones. Template fidelity remains blocked until independent bytes and token expectations are reviewed.

## Evidence and rollout

Source basis — server/chat_messages.py:208–215, chat_templates.py:145–211, frontend.py:668–725 and 1011–1165, output.py:412–442 and 938–975. Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.

**TOOL-1 · 1.3** — Observe two independent lookup_place calls in one real response and the literal UTF-8 split on the original streamed bytes. Sequential delivery by index is valid. Separately feed fixtures/tool-interleaved.sse through the production Attach stream decoder and match both indexed results to fixtures/tool-expected.json. Require distinct live IDs, complete indexed arguments and correctly linked replay. The independent 0,1,0,1 compatibility stream must reconstruct both bindings exactly. A missing leg blocks TOOL-1. Wrong reconstruction fails. Fixture events cannot substitute for a live call or its UTF-8 split.
