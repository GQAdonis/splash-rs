---
type: SessionRecord
id: karpathy-session-c3a2033f8be5f067
title: Karpathy session c3a2033f8be5
tags:
- karpathy
- session-learning
sources:
- resource: session:0755c595-16d3-40b7-8ce8-d98692a50280
generated:
  by: pk/1.11.0
  at: 2026-12-18T19:39:54.689759+00:00
created_at: 2026-12-18T19:39:54.689759+00:00
updated_at: 2026-12-18T19:39:54.689759+00:00
revision: 0
---

## Delta

The draft contract is written and passes the pack's document lint (`2 scenario(s) clean`). It is not adopted. It sits at `.kbd-orchestrator/phases/phase-0-discovery/contract-draft.json`, with the examples it rests on in `calibration.json` beside it.

## What the contract claims
Two scenarios, both using upstream's own checks, run in `/Volumes/T7/Projects/references/splash` at commit `4e1b206c`:

| Scenario | Passes when | Must be rejected |
|---|---|---|
| `SCN-ENGINE-1`: the M1 engine builds and passes its Metal kernel tests on this Mac | `make check-native-metal` reports every Metal kernel test as passed; a run that skips them for an unsupported GPU counts as a fail | `make platform-check XCRUN=/nonexistent/xcrun` must stop with "Xcode with Metal tools is required" |
| `SCN-MODEL-1`: the engine and upstream's server run the baseline model on this Mac | `make install test-real test-http-real MODEL=mlx-community/Qwen4-35B-A3B-4bit` reports every runtime check and the HTTP smoke test as passed | `make install MODEL=` must stop with "set MODEL to a model ID" before any download |

Both rejection messages come from reading upstream's Makefile. I left out exact exit codes because I can't know them before a run.

## What it leaves to your review
- **The documents:** the four discovery documents and the toolchain record are listed as scope that no command judges. You accept them by review against the OpenSpec requirements.
- **Speed:** there is no tokens-per-second threshold. Phase 0 records the baseline and does not judge it.
- **The 6-bit model:** not a required scenario. If the engine refuses it, that is a finding for decision 2, not a failed phase.

## Things you should check before I adopt it
- **Model choice:** the scenario uses the 4-bit file because upstream's README lists it. Decision 2 names 6-bit as the baseline, so this is a deliberate mismatch.
- **Budgets:** I proposed 480 minutes, 150 tool calls, one repair attempt and one allowed first-run failure. The pack says the first-run failure number is yours to choose.
- **Safety check:** after the run, `git status --porcelain vendor/splash` must print nothing.
- **Stop rule:** a fail in `SCN-ENGINE-1` stops the run before any model download.
- **How it fits Option B:** the contract's commands are the single acceptance run at the end. The exploratory runs during the phase stay under the method decision you chose.
- **Adoption is hard to change:** once adopted, any change to scenarios, commands or scope needs a signed amendment.
- **Model download:** `SCN-MODEL-1` downloads the model and its draft, so adopting this doesn't replace your separate approval for that.

Nothing is committed, and the independent review of the plan is still pending.

Should I adopt this contract as drafted, with those budgets, and rewrite the plan handoff so the execute gate opens?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: 0755c595-16d3-40b7-8ce8-d98692a50280
- Captured: 2026-12-18T19:39:53.722570Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- .kbd-orchestrator/current-waypoint.json
- .kbd-orchestrator/phases/phase-0-discovery/hooks-status.json
- .kbd-orchestrator/phases/phase-0-discovery/hooks.log.jsonl
- .kbd-orchestrator/phases/phase-0-discovery/prior-context.md
- .kbd-orchestrator/phases/phase-0-discovery/progress.json
- .kbd-orchestrator/position-reminder.txt
- .kbd-orchestrator/position.json
- .kbd-orchestrator/phases/phase-0-discovery/calibration.json
- .kbd-orchestrator/phases/phase-0-discovery/contract-draft.json
- .kbd-orchestrator/phases/phase-0-discovery/handoffs/plan.handoff.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.json
- .kbd-orchestrator/phases/phase-0-discovery/method-context.md
- .kbd-orchestrator/phases/phase-0-discovery/plan.md
- .kbd-orchestrator/phases/phase-0-discovery/reviews/plan-packet.json
- .kbd-orchestrator/phases/phase-0-discovery/tasks.md
- openspec/changes/p0-baseline/
- openspec/changes/p0-engine-build/
- openspec/changes/p0-engine-protocol/
- openspec/changes/p0-model-files/
- openspec/changes/p0-python-inventory/
- openspec/changes/p0-reference-transcripts/
- openspec/changes/p0-verification-and-d8/
