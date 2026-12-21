## 1. Expose the same chat journey in both host modes

scope: crates/splash-core/**, crates/splash-engine/**, crates/splash-chat/**

Predecessor: p2a-inline-media. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Extend the public request, event, result and error types without losing the Phase 1 text journey (HOST-1)
- [ ] 1.2 Connect Managed to the shared rendering, constraint and media paths with cancellation, deadline and engine ownership intact (HOST-1)
- [ ] 1.3 Preserve indexed calls, reasoning, timings, usage and typed failures over Attach, including stream drop and owner survival (HOST-1)

See [Task model assignments](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/plan.md#task-model-assignments) for `phase-2a-chat-completions-parity` / `p2a-public-hosts` / 1.1, 1.2, 1.3. Await owner review before implementation.
