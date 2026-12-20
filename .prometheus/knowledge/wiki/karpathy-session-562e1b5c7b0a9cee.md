---
type: SessionRecord
id: karpathy-session-562e1b5c7b0a9cee
title: Karpathy session 562e1b5c7b0a
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T23:53:47.920010+00:00
created_at: 2026-12-19T23:53:47.920010+00:00
updated_at: 2026-12-19T23:53:47.920010+00:00
revision: 0
---

## Delta

All the Phase 1 code is written: seven production changes and the scenario suite, 28 of 29 tasks, about 14,800 lines. None of it has been compiled or run; the first build is the acceptance run, and that needs you.

## What the acceptance run needs from you

- **Your go-ahead.** The contract requires your approval for the run. It builds the workspace, lints it, then runs eight scenarios and eight failure checks; the model-loading ones each load the 31 GB model.
- **Other applications closed.** Swap is at 13.2 GB of 14.3 GB used right now, which is the condition that spoiled two of the Phase 0 runs.
- **The pins in `versions.toml`.** The file is still empty; the permission check refused my edit twice. The block is in `docs/decisions/0002-phase-1-dependencies.md`.

## What the scenario author found

- **PROTO-1 may fail on two fixture frames.** The spec says every Request frame in upstream's file round-trips, and the suite includes the image and scoring requests. If the encoder's validation refuses either one, the scenario fails. I'd rather see that than narrow the check beforehand.
- **A host started while the server is still loading is refused, not attached.** SIDE-1 therefore starts the host only after the sidecar is ready.
- **ENG-1 is stricter than the spec wording.** "Ready again" also requires a new engine process id, so a stale ready answer can't pass it.
- **SIDE-2 needs a non-loopback address.** Without one it fails with a message starting `BLOCKED:`, and I'd record the verdict as blocked by hand.
- **The LIB-2 failure check has a weak spot.** If the model stops by itself within 30 seconds, the "did not drop the stream" check could pass when it should fail.
- **Token ids in PROTO-1 are compared by count only**, to keep ids out of test output.
- **The packet's `--tags @ID` spelling is correct** for your cucumber fork, confirmed from its source.

## What to expect

A first-run failure is close to certain. Each writer listed library calls it could not confirm for the pinned versions (tokio, clap, tracing-subscriber, the cucumber fork, and whether the tokenizer can be shared across threads). The contract allows three repair attempts, each needing your authorization.

No independent review has run; every crate has been read only by its author.

Shall I run the acceptance packet once you have closed other applications and inserted the pins?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T23:47:50.067953Z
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
