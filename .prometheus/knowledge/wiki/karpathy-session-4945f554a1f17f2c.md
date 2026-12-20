---
type: SessionRecord
id: karpathy-session-4945f554a1f17f2c
title: Karpathy session 4945f554a1f1
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T15:10:32.796064+00:00
created_at: 2026-12-19T15:10:32.796064+00:00
updated_at: 2026-12-19T15:10:32.796064+00:00
revision: 0
---

## Delta

The engine-protocol rewrite came back and I closed its two document tasks, so `p0-engine-protocol` is at 2 of 3. Everything that can be done without a model is now done; the model download is still waiting on your answer.

## Engine protocol record

`docs/discovery/engine-protocol.md` is rewritten against the pinned commit (386 lines). I confirmed the version constants and the restart code against the source myself; the rest I have not read line by line.

- **Protocol version 20, status schema 8,** identical on the engine and Python sides. There is no version negotiation: a mismatch is fatal.
- **Transport is a child process on stdin and stdout pipes,** with no socket. The source supports the plan's D2 choice; the document does not decide it.
- **Version 18 went to 20 in one upstream commit** (`81c212a1`, 2026-12-12). It added three frame types and moved image pixels out of the request into frames the engine asks for.
- **18 open items remain,** each with the check that would settle it. Most need a running engine, which is task 1.3.

## Disagreements with the plan

- **Restart rule (FR-ENG-3):** the plan says restart, delay on a repeat within 60 seconds, stop after the third failure. The source restarts at once, then waits 5, 10, 20, 40, 60 seconds, and stops at the sixth short-lived failure in a row.
- **Cache salt:** upstream fills the single 128-bit salt field from the client's value alone. The tenant salt rule has to be built on the Rust side; nothing upstream does it.
- **"Engine upgrade is a binary swap"** holds only while the protocol version is unchanged.
- **Message list (FR-ENG-2)** omits several message types, including the mask and pixel requests the gateway must answer inside the generation loop.

These still need recording in `verification.md`, which belongs to the last change.

## Phase position

| Change | Tasks | State |
|---|---|---|
| `p0-engine-build` | 3/3 | done |
| `p0-python-inventory` | 3/3 | done |
| `p0-model-files` | 2/3 | install waits on your approval |
| `p0-engine-protocol` | 2/3 | last task needs a running engine with a model |
| `p0-baseline`, `p0-reference-transcripts`, `p0-verification-and-d8` | 0 | depend on the model install |

Want me to run `make install MODEL=mlx-community/Qwen4-35B-A3B-4bit` in the references checkout, downloading about 33 GB from Hugging Face and creating upstream's `.venv` there?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T15:03:31.073702Z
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
- .kbd-orchestrator/phases/phase-0-discovery/calibration.json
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
- docs/discovery/verification.md
- openspec/changes/p0-baseline/
- openspec/changes/p0-engine-build/
- openspec/changes/p0-engine-protocol/
- openspec/changes/p0-model-files/
- openspec/changes/p0-python-inventory/
- openspec/changes/p0-reference-transcripts/
- openspec/changes/p0-verification-and-d8/
