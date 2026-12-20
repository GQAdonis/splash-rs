---
type: SessionRecord
id: karpathy-session-049ed5d72b155040
title: Karpathy session 049ed5d72b15
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T17:06:41.961748+00:00
created_at: 2026-12-19T17:06:41.961748+00:00
updated_at: 2026-12-19T17:06:41.961748+00:00
revision: 0
---

## Delta

There is no Python of ours in this repo, and there is no Rust service yet to test. The Python that has been running is upstream Splash's own, unmodified, and it has run for three reasons:

- **Building the engine.** Upstream's Makefile calls `python3` around every compile step. The rule is that we don't change the vendored build, so building the engine means running that.
- **Installing models.** `make install` runs upstream's `install/models.py`, which is what downloaded and linked the weights.
- **Measuring the reference.** Phase 0's goals include a baseline and reference transcripts taken from the upstream server, which is the Python one. They are the yardstick the Rust service gets compared against later, for the "same single-user engine speed" goal and for API parity.

The test I proposed is in that third group. It tests upstream's server, not our product, and I should have said so more plainly: half of it (`test-http-real`) starts the Python server, and the other half (`test-real`) is native C++ test binaries with no server at all.

Behaviour tests against the actual Rust service can't happen in this phase as it stands. The project rules say no product code until Phase 0's exit criteria are met, and the Gherkin scenarios run at the end of each later phase, starting with Phase 1.

So the choice is about how much of the Python reference you still want:

1. **Keep Phase 0 as planned.** Run the upstream server once to record the baseline and transcripts, then never again. The Rust service has measured numbers and recorded behaviour to be judged against.
2. **Native reference only.** Run the C++ oracle and engine benchmarks, skip the Python server. We keep engine-level numbers but lose the HTTP-level reference transcripts, so API parity would be judged against upstream's documentation and source instead of recorded behaviour.
3. **Drop the reference runs and move to Rust.** Close Phase 0 on the documents already written and start Phase 1. This is the fastest path to testing the real service, but nothing measured would back the speed goal or the parity claim.

Options 2 and 3 change the adopted plan and contract (the contract's model scenario is `test-real test-http-real`), so they need a signed amendment from you. I'd take option 1 or 2: the reference is cheap to capture now and can't be recovered later without running the Python again.

I have not started any test. The model downloads are still running.

Which of the three do you want?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T17:06:40.698494Z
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
