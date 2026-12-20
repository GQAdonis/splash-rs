---
type: SessionRecord
id: karpathy-session-cdad2cebbd00547c
title: Karpathy session cdad2cebbd00
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T17:04:49.830698+00:00
created_at: 2026-12-19T17:04:49.830698+00:00
updated_at: 2026-12-19T17:04:49.830698+00:00
revision: 0
---

## Delta

The 4-bit Qwen4-35B-A3B install is ready to test: the installer's own check passes on it and the weights resolve to `/Volumes/T7/models`. I have not started the test.

## Downloads

The 6-bit download stalled the same way the first one did, at 27% with no traffic for five minutes. I replaced the queue with one that restarts a run when the cache has not grown for four minutes, up to eight attempts per model. It resumed and is at 28% (13.21 of 46.05 GB) and moving. Qwen3.8-27B follows it.

Both stalls happened on anonymous requests, since I am not sending your Hugging Face token. Using the token would likely make this faster and steadier; say so if you want that.

## What I checked for the 4-bit test

- **Installer check:** `install/models.py --model mlx-community/Qwen4-35B-A3B-4bit verify` printed `preflight passed (quick)`, exit 0, run offline.
- **File locations:** the installation's weight and draft links point into `/Volumes/T7/models`, at revisions `8f55c017…` and `c5a91526…`. Target weights are 30 GB on disk, the draft 754 MB.
- **Vision fixture:** `dev/tests/fixtures/vision-parity/qwen4-35b-a3b` exists, so the vision parity part will run.
- **Dry run:** `make -n test-real test-http-real` resolves and exits 0.

## What the test will do

The command is the contract's model scenario minus the install step:

`make -C /Volumes/T7/Projects/references/splash test-real test-http-real MODEL=mlx-community/Qwen4-35B-A3B-4bit`

- **`test-real`:** vision parity twice, then the runtime oracle five times, each loading the model.
- **`test-http-real`:** upstream's Python server on a loopback port with the HTTP smoke test.
- **Environment:** plugin shims off `PATH`, `HF_HUB_CACHE=/Volumes/T7/models`, and `HF_HUB_OFFLINE=1` so no run contacts the Hub.
- **Evidence:** raw log, exit status and times go to `docs/discovery/evidence/2026-12-19-model-test-4bit/`.

This would be a discovery run, not the contract's one boundary run of SCN-MODEL-1.

## Risks

- **Memory is tight.** The weights are 30 GB and the oracle has no memory guard; it stops if the weights do not fit above the system reserve. The Mac shows about 19 GB inactive and 12 GB file-backed, with little outright free. Closing OrbStack (2.6 GB) and other large apps first would help.
- **Running beside the download** adds disk contention on the same drive and holds another 2.8 GB. Waiting until the downloads finish is the cleaner run.
- **The binary may be relinked.** The dry run lists a relink of `build/splash` and two new test binaries. If the relink happens, the hash recorded in `0001-toolchain.md` changes and I'll record the new one.
- **Duration is unknown.** I have no measurement for seven model loads on this Mac.
- **The earlier kernel-test failure** (the oQh pipeline) is in a different format from this model, but whether it affects this run is still unverified; this test would answer that.

Want me to run `make test-real test-http-real MODEL=mlx-community/Qwen4-35B-A3B-4bit` in the references checkout as soon as the two remaining downloads finish?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T17:04:44.079730Z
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
