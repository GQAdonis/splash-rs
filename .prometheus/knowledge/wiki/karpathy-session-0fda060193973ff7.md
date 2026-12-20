---
type: SessionRecord
id: karpathy-session-0fda060193973ff7
title: Karpathy session 0fda06019397
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T23:10:12.655470+00:00
created_at: 2026-12-19T23:10:12.655470+00:00
updated_at: 2026-12-19T23:10:12.655470+00:00
revision: 0
---

## Delta

The core library is written (about 2,500 lines), so five of eight changes are done. The HTTP API and both binaries are now being written in the background; nothing has been built or run.

Three things from the library work need your ruling, and one is a gap against the plan:

- **A second engine with a memory cap isn't available.** FR-LIB-9 lets a host insist on its own engine alongside a running one. I specified the builder option to mean "never attach; fail if an engine is already running", which is what the server needs. A host can't start a capped second engine in Phase 1.
- **Attaching ignores the model.** A host that asks for model A while a server is serving model B attaches anyway; only `model_id()` reveals the difference. The choice is to refuse or to attach.
- **Start race.** Two managed hosts starting at the same instant can both find no discovery record and both start an engine. There is no lock file.

One risk I've asked the next writer to check by reading: the library assumes the tokenizer and template objects can be shared across threads. If they can't, the build fails at the boundary until the code is restructured.

I also corrected the dependency record: `reqwest` is used by the library's Attach mode and the CLI, not only by the scenarios.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T22:48:42.886965Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- .kbd-orchestrator/current-waypoint.json
- .kbd-orchestrator/phases/phase-0-discovery/hooks-status.json
- .kbd-orchestrator/phases/phase-0-discovery/hooks.log.jsonl
- .kbd-orchestrator/phases/phase-0-discovery/prior-context.md
- .kbd-orchestrator/phases/phase-0-discovery/progress.json
- .kbd-orchestrator/position-reminder.txt
- .kbd-orchestrator/position.json
- .prometheus/gotchas.md
- .prometheus/session-log.md
- AGENTS.md
- Cargo.toml
- README.md
- docs/discovery/engine-protocol.md
- docs/discovery/python-inventory.md
- src/main.rs
- .kbd-orchestrator/phases/phase-0-discovery/.memory-writeback.tsv
- .kbd-orchestrator/phases/phase-0-discovery/accuracy.json
- .kbd-orchestrator/phases/phase-0-discovery/adopted-contract.json
- .kbd-orchestrator/phases/phase-0-discovery/adopted/
- .kbd-orchestrator/phases/phase-0-discovery/amendments/
- .kbd-orchestrator/phases/phase-0-discovery/calibration.json
- .kbd-orchestrator/phases/phase-0-discovery/closure-packet.md
- .kbd-orchestrator/phases/phase-0-discovery/closure.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-amendment-candidate.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-candidate.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-draft.json
- .kbd-orchestrator/phases/phase-0-discovery/execute-dispatch.json
- .kbd-orchestrator/phases/phase-0-discovery/execution.md
- .kbd-orchestrator/phases/phase-0-discovery/handoffs/plan.handoff.json
- .kbd-orchestrator/phases/phase-0-discovery/handoffs/reflect.handoff.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.md
- .kbd-orchestrator/phases/phase-0-discovery/plan.md
- .kbd-orchestrator/phases/phase-0-discovery/reflection.md
- .kbd-orchestrator/phases/phase-0-discovery/reviews/plan-packet.json
- .kbd-orchestrator/phases/phase-0-discovery/tasks.md
- .kbd-orchestrator/phases/phase-1-rust-server/
- .prometheus/progress-memory-receipts/
- bins/
- crates/
