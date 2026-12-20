Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-server-and-cli` / task ID.

## 1. Build the server and CLI binaries

- [x] 1.1 Write configuration loading and validation
- [x] 1.2 Write server start-up, discovery record handling, sidecar mode and graceful shutdown in rustysplashd
- [x] 1.3 Write rustysplash with serve and status

- [x] 1.4 Remove the redundant must_use attribute from ServeError::exit_code

- [x] 1.5 Require the published loopback IP in the resolved daemon host list
