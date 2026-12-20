---
type: SessionRecord
id: karpathy-session-1a211713a2e6a071
title: Karpathy session 1a211713a2e6
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T18:21:38.716159+00:00
created_at: 2026-12-19T18:21:38.716159+00:00
updated_at: 2026-12-19T18:21:38.716159+00:00
revision: 0
---

## Delta

All five model repositories are installed in `/Volumes/T7/models`, and the model-files change is closed (3 of 7 changes done, one cancelled). The native reference run has started.

| Repository | Size on disk |
|---|---|
| Qwen4-35B-A3B 4-bit | 30 GB |
| Qwen4-35B-A3B 6-bit | 43 GB |
| Qwen3.8-27B 4-bit | 15 GB |
| Qwen4-35B-A3B DFlash2 draft | 0.75 GB |
| Qwen3.8-27B DFlash2 draft | 3.6 GB |

- **Revisions:** each installed revision matches the one recorded earlier in `verification.md`.
- **Separate installs:** the 4-bit and 6-bit Qwen4 files each have their own installation; neither replaced the other.
- **Stalls:** the anonymous downloads kept stalling. The watchdog restarted the 6-bit install four times and Qwen3.8-27B twice; every restart reused finished files.
- **Internal disk:** the Hugging Face cache there did not change. The drive has 135 GB free.

The native reference is now in its first step, vision parity on the 4-bit model under Metal validation. The runtime oracle and the two decode benchmarks follow. I'll report when it exits, then write the baseline, the exit summary and run the boundary packet.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T17:36:08.396386Z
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
- docs/discovery/engine-protocol.md
- docs/discovery/python-inventory.md
- .kbd-orchestrator/phases/phase-0-discovery/adopted-contract.json
- .kbd-orchestrator/phases/phase-0-discovery/adopted/
- .kbd-orchestrator/phases/phase-0-discovery/amendments/
- .kbd-orchestrator/phases/phase-0-discovery/calibration.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-amendment-candidate.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-candidate.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-draft.json
- .kbd-orchestrator/phases/phase-0-discovery/execute-dispatch.json
- .kbd-orchestrator/phases/phase-0-discovery/execution.md
- .kbd-orchestrator/phases/phase-0-discovery/handoffs/plan.handoff.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.md
- .kbd-orchestrator/phases/phase-0-discovery/plan.md
- .kbd-orchestrator/phases/phase-0-discovery/reviews/plan-packet.json
- .kbd-orchestrator/phases/phase-0-discovery/tasks.md
- docs/decisions/0001-toolchain.md
- docs/discovery/evidence/
- docs/discovery/inprocess-feasibility.md
- docs/discovery/verification.md
- openspec/changes/p0-baseline/
- openspec/changes/p0-engine-build/
- openspec/changes/p0-engine-protocol/
- openspec/changes/p0-model-files/
- openspec/changes/p0-python-inventory/
- openspec/changes/p0-reference-transcripts/
- openspec/changes/p0-verification-and-d8/
