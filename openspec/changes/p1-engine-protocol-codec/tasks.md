Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-engine-protocol-codec` / task ID.

## 1. Encode and decode the engine frame protocol

- [x] 1.1 Write the header, frame type codes, limits and error enum
- [x] 1.2 Write the typed text Request and the Cancel, Stop, StatusRequest and ReleaseRequest encoders
- [x] 1.3 Write the decoders for all eleven engine events and the incremental frame decoder with payload bounds
- [x] 1.4 Write the status document view with raw JSON preserved

- [x] 1.5 Resolve the two Phase 1 B4 protocol Clippy diagnostics
