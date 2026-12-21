## 1. Expose the same chat journey in both host modes

scope: crates/splash-core/**, crates/splash-engine/**, crates/splash-chat/**

Predecessor: p2a-inline-media. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Extend the public request, event, result and error types without losing the Phase 1 text journey (HOST-1)
- [ ] 1.2 Connect Managed to the shared rendering, constraint and media paths with cancellation, deadline and engine ownership intact (HOST-1)
- [ ] 1.3 Preserve indexed calls, reasoning, timings, usage and typed failures over Attach, including stream drop and owner survival (HOST-1)
