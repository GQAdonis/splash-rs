---
type: SessionRecord
id: karpathy-session-e53b184f9b918b69
title: Karpathy session e53b184f9b91
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-20T11:46:31.633536+00:00
created_at: 2026-12-20T11:46:31.633536+00:00
updated_at: 2026-12-20T11:46:31.633536+00:00
revision: 0
---

## Delta

Here is the prompt. Open the repository in Codex desktop on branch `feat/phase-1-rust-server`, select `gpt-6.3-astra`, and paste it.

Before writing it I linked twelve more skills into `~/.codex/skills`, because the prompt depends on them and Codex had only the three from earlier: `kbd-assess`, `kbd-spec`, `kbd-plan`, `kbd-execute`, `kbd-reflect`, `kbd-new-child`, `kbd-child-exit`, `kbd-next-child`, `kbd-next-phase`, `vlbv`, `value-scenario-discovery` and `value-scenario-verify`. They are symlinks to the Prometheus skill pack; delete them if you'd rather not have them.

```text
You are taking over the RustySplash project in /Volumes/T7/Projects/prometheus/splash-rs on branch
feat/phase-1-rust-server (commit a9f24a6, pushed to origin). You are the lead for the agent team defined in
.agent-team/rustysplash-core/team.json; its Codex role definitions are in .codex/agents/*.toml.

GOAL
1. Create and execute a child phase of phase-1-rust-server that implements the fixes and recommendations in
   .agent-team/rustysplash-core/reviews/2026-12-20-phase-1-pre-boundary-review.md.
2. Then finish phase-1-rust-server (its acceptance run, review, closure, reflection).
3. Then continue through the remaining phases of docs/splash-rs-architecture-spec-plan.md Section 8, in order,
   using the agent team, stopping at every gate listed under STOP below.

READ FIRST, IN THIS ORDER
1. AGENTS.md (hard rules and the verification method; it overrides your defaults).
2. .kbd-orchestrator/phases/phase-1-rust-server/harness-handoffs/codex-brief-2026-12-20.md
3. .kbd-orchestrator/phases/phase-1-rust-server/harness-handoffs/codex-20261220T113052Z.md
   (written before the commit: it says main and a dirty tree; the branch and a clean tree are correct).
4. .agent-team/rustysplash-core/reviews/2026-12-20-phase-1-pre-boundary-review.md
5. .agents/RUST_ENGINEERING.md, then the skills it routes to under .agents/skills/.
6. .kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json and method-context.md.
7. .prometheus/gotchas.md and the last entry of .prometheus/session-log.md.
Then run: timeout 30 prometheus kbd --path "/Volumes/T7/Projects/prometheus/splash-rs" status --json </dev/null
and state the phase, stage and revision you observe before changing anything. If it is not phase
phase-1-rust-server, stage execute, stop and report.

THE STATE YOU INHERIT
- About 14,800 lines of Rust in crates/, bins/ and features/. None of it has ever been compiled, linted or run.
- The review found 7 HIGH, 13 MEDIUM and 16 LOW findings plus 6 scenario-suite findings. It was done by reading,
  by the same model family that wrote the code. Treat its findings as leads to confirm, not as facts.
- All dependencies are at the newest published versions as of 2026-12-20. Cargo.lock is stale; do not use --locked.

CHILD PHASE
Create it with the kbd-new-child skill under phase-1-rust-server, named p1-review-remediation. Run it through
the KBD lifecycle (assess, spec, plan, execute, reflect) with OpenSpec changes, driving every task through
kbd-apply begin-task and end-task. Never hand-edit progress.json, current-waypoint.json, position.json or
position-reminder.txt.

Scope, in this order:
A. H1, H2 and H7 as one change: an exclusive advisory lock on <home>/engine.lock taken before the engine is
   spawned and held for the life of the backend; the lock, not the pid, decides liveness; ownership is checked
   before the listener binds.
B. H3: move the serve call into splash-api and remove axum from bins/rustysplashd.
C. H4: refuse non-loopback Host headers; allowed hosts carried in ApiConfig.
D. H5: a configurable pending-request cap (default 64) with a typed, retryable engine_busy error.
E. H6: refuse queued and new calls before the supervisor stops an engine; publish Failed before terminate.
F. The compile-time Send + Sync assertion for ChatTemplate, and every item under "Still unconfirmed".
G. MEDIUM findings M1, M2, M4, M5, M6, M8, M10, M12, M13.
H. LOW findings that are cheap

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-20T11:34:15.212843Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- .kbd-orchestrator/current-waypoint.json
- .kbd-orchestrator/phases/phase-1-rust-server/hooks-status.json
- .kbd-orchestrator/phases/phase-1-rust-server/hooks.log.jsonl
- .kbd-orchestrator/phases/phase-1-rust-server/progress.json
- .kbd-orchestrator/phases/phase-1-rust-server/tasks.md
- .kbd-orchestrator/position-reminder.txt
- .kbd-orchestrator/position.json
- bins/rustysplashd/src/serve.rs
- crates/splash-core/Cargo.toml
- crates/splash-core/src/builder.rs
- crates/splash-core/src/discovery.rs
- crates/splash-core/src/home.rs
- crates/splash-core/src/lib.rs
- crates/splash-core/src/managed.rs
- crates/splash-core/src/splash.rs
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/launch.rs
- crates/splash-engine/src/supervisor.rs
- openspec/changes/p1-server-and-cli/design.md
- .kbd-orchestrator/phases/phase-1-rust-server/amendments/review-remediation.json
- .kbd-orchestrator/phases/phase-1-rust-server/children/
- .kbd-orchestrator/phases/phase-1-rust-server/review-amendment-candidate.json
- openspec/changes/p1r-admission/
- openspec/changes/p1r-compatibility/
- openspec/changes/p1r-diagnostics/
- openspec/changes/p1r-lifecycle/
- openspec/changes/p1r-loopback/
- openspec/changes/p1r-ownership/
- openspec/changes/p1r-serve/
- openspec/changes/p1r-stop/
