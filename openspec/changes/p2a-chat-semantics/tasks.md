## 1. Render conversations and preserve tool identity

scope: crates/splash-chat/**

Predecessor: None. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Represent tool declarations, assistant calls, tool results, template controls and reasoning history without a dependency on HTTP (TOOL-1, THINK-1)
- [ ] 1.2 Apply the selected template and tokenizer with pinned defaults, sampling precedence, added tokens and input validation (TOOL-1, THINK-1)
- [ ] 1.3 Project visible text, reasoning and typed calls incrementally and completely, preserving index, ID, termination and replay (TOOL-1, THINK-1)

**1.3 · TOOL-1** — Use independent parallel lookup_place calls for Vale Orchard and Café Orchard. On the live stream let the client read through C3 of the literal UTF-8 é and resume at A9 on its next read, without altering bytes or call order. Require the exact decoded Café Orchard at the original call index without a replacement character. Escaped-only output, a missing split or a fabricated stream leaves the split NOT_EXERCISED and blocks TOOL-1. Wrong reconstruction on a witnessed split is FAIL.

**TOOL-1 · 1.3** — Observe two independent lookup_place calls in one real response and the literal UTF-8 split on the original streamed bytes. Sequential delivery by index is valid. Separately feed fixtures/tool-interleaved.sse through the production Attach stream decoder and match both indexed results to fixtures/tool-expected.json. Require distinct live IDs, complete indexed arguments and correctly linked replay. The independent 0,1,0,1 compatibility stream must reconstruct both bindings exactly. A missing leg blocks TOOL-1. Wrong reconstruction fails. Fixture events cannot substitute for a live call or its UTF-8 split.

See [Task model assignments](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/plan.md#task-model-assignments) for `phase-2a-chat-completions-parity` / `p2a-chat-semantics` / 1.1, 1.2, 1.3. Await owner review before implementation.
