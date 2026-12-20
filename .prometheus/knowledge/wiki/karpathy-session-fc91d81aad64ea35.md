---
type: SessionRecord
id: karpathy-session-fc91d81aad64ea35
title: Karpathy session fc91d81aad64
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T23:35:43.050053+00:00
created_at: 2026-12-19T23:35:43.050053+00:00
updated_at: 2026-12-19T23:35:43.050053+00:00
revision: 0
---

## Delta

The HTTP API and both binaries are written, so all seven production changes are done; the behaviour scenarios are now being written in the background. Nothing has been built or run, and the pins are still not in `versions.toml`.

Where the API follows upstream's documentation instead of my design, for you to overturn if you disagree:

- **Body limit:** 128 MiB, as upstream documents, not the 32 MiB I had specified.
- **Deadline:** an expired request deadline answers 504 `request_timeout`.
- **Model name:** a request naming a model other than the served one gets 404 `model_not_found`.
- **Wrong method on a served path:** 404, not 405.

Three behaviours you may not expect:

- **The server listens before the model loads.** `/health` answers 200 and `/ready` answers 503 during the load, and every other route answers 503 `not_ready` until the engine is ready.
- **A permanently failed engine doesn't stop the server.** Upstream exits with status 69 after a crash loop. Here the server stays up and answers 500 `engine_failed`.
- **`rustysplash status` always prints `mode: attach`,** even for a managed server, because the library overwrites the mode when it reads status over HTTP. This is a small defect I've left for the repair pass.

Still unconfirmed by reading: whether the tokenizer and template objects can be shared across threads in the pinned versions. Older versions can, and the first build will tell.

Once the scenarios are written, the next step is the single acceptance run. It loads the 31 GB model several times and needs other applications closed and your go-ahead.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T23:20:10.112510Z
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
