Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-engine-supervisor` / task ID.

## 1. Supervise the engine as a child process

- [x] 1.1 Write the Engine trait, the typed request, event, error and state types
- [x] 1.2 Write the process implementation: spawn, reader, writer and stderr tasks, and start-up to Ready
- [x] 1.3 Write request routing, cancellation, stop and the status and release calls
- [x] 1.4 Write failure detection, the restart policy and shutdown
