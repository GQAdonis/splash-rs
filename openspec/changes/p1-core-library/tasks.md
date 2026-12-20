Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-core-library` / task ID.

## 1. Compose the public splash-core API

- [x] 1.1 Write the public types, the builder and artifact lookup
- [x] 1.2 Write Managed mode: supervisor plus chat layer, typed event stream, cancellation on drop, status and shutdown
- [x] 1.3 Write the discovery record and the install cache salt
- [x] 1.4 Write Attach mode over the loopback address

- [x] 1.5 Enforce one request deadline across Managed and Attach and bound sidecar readiness and status
