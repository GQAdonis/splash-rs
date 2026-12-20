Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-0-discovery/plan.md`, section "Task model assignments", keyed by `phase-0-discovery` / `p0-engine-build` / task ID.

## 1. Build the pinned M1 engine and record the toolchain

- [x] 1.1 Write docs/decisions/0001-toolchain.md with tool versions, checkout path and build commands
- [x] 1.2 Build the engine at the pinned commit in the references checkout and record the result and artifact identity
- [x] 1.3 Record whether the build needed Python and confirm vendor/splash has no changes
