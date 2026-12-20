---
type: SessionRecord
id: karpathy-session-fb14d41fb9e387b0
title: Karpathy session fb14d41fb9e3
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T17:10:38.446542+00:00
created_at: 2026-12-19T17:10:38.446542+00:00
updated_at: 2026-12-19T17:10:38.446542+00:00
revision: 0
---

## Delta

Recorded: Phase 0 takes a native reference only, and the upstream Python server will not be run. Nothing of that server has run so far; the HTTP smoke test I proposed is dropped.

## What I changed

- **Decision on record:** `KBD-SCOPE-phase-0-discovery-native-reference-only`, in your words and dated today.
- **Reference transcripts change cancelled:** `p0-reference-transcripts` existed only to capture from the upstream server.
- **Baseline narrowed:** `p0-baseline` now covers only what native binaries measure. Time to first token and throughput at 1, 2, 4 and 8 clients are server-level numbers, so they wait for the Rust service.
- **Engine protocol open items:** the ones that need a client speaking the frame protocol stay unverified until the Rust engine client exists. The only existing client is the Python server.
- **Memory saved** so future sessions don't propose upstream-server tests again.

## What still runs once

`make test-real` on the 4-bit model: vision parity and the C++ runtime oracle. I'll run it once when the downloads finish, so it doesn't compete with them for memory and disk.

One caveat: upstream's Makefile and installer are themselves Python tooling (`python3` around each compile, `install/models.py` for the model links). I can't avoid those without changing the vendored build. No server is involved.

## Needs your signature

The bound contract still names `test-http-real`, and changing a bound contract needs a manifest signed with your key. I prepared both files and the amended contract passes the adoption lint:

- **Amended contract:** `contract-amendment-candidate.json`. The model scenario becomes `make install test-real`, with no Python server. I also corrected the macOS version from 26.7.4 to 27.3 in the same amendment so you sign once; say so if you want that left out.
- **Manifest to sign:** `amendments/amend-contract-7b2194da.json`.

Both are in `.kbd-orchestrator/phases/phase-0-discovery/`. To sign, from that directory:

`ssh-keygen -Y sign -f <your private key> -n prometheus-kbd-scope-amendment amendments/amend-contract-7b2194da.json`

Once the `.sig` file exists I'll bind the amended contract. Until then the phase is bound to the old one, which only matters at the final boundary run.

## Downloads

The 6-bit file is at 40% (18.45 of 46.05 GB). It pauses often; the watchdog restarts it if it stalls for four minutes.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T17:10:37.575885Z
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
- docs/discovery/verification.md
- openspec/changes/p0-baseline/
- openspec/changes/p0-engine-build/
- openspec/changes/p0-engine-protocol/
- openspec/changes/p0-model-files/
- openspec/changes/p0-python-inventory/
- openspec/changes/p0-reference-transcripts/
- openspec/changes/p0-verification-and-d8/
