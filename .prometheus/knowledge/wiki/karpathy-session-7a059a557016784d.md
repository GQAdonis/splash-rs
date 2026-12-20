---
type: SessionRecord
id: karpathy-session-7a059a557016784d
title: Karpathy session 7a059a557016
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T21:43:00.142242+00:00
created_at: 2026-12-19T21:43:00.142242+00:00
updated_at: 2026-12-19T21:43:00.142242+00:00
revision: 0
---

## Delta

Phase 1 is specified and planned, and it now waits on two things only you can do: adopt the contract and paste the dependency pins. No Rust is written yet.

## What exists now

- **Your three decisions are recorded**: behaviour-only scenarios with the first measured speeds as the baseline, the 4-bit model, and one fixed server-generated cache salt per install.
- **Eight OpenSpec changes, 29 tasks**, all passing strict validation and registered with the runtime:

| # | Change | Tasks |
|---|---|---|
| 1 | `p1-workspace-scaffold` | 3 |
| 2 | `p1-engine-protocol-codec` | 4 |
| 3 | `p1-engine-supervisor` | 4 |
| 4 | `p1-chat-minimal` | 4 |
| 5 | `p1-core-library` | 4 |
| 6 | `p1-http-api` | 3 |
| 7 | `p1-server-and-cli` | 3 |
| 8 | `p1-behaviour-scenarios` | 4 |

- **Plan**: `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`.
- **Contract candidate**: `contract-candidate.json` in the same folder; the adoption lint prints `8 scenario(s) clean (contract v2)`.
- **Dependency proposal**: `docs/decisions/0002-phase-1-dependencies.md`, with a TOML block for `versions.toml`. Crate versions are today's latest from `cargo search`. The cucumber and gherkin pins are your forks' head commits.

## The contract I'm asking you to adopt

Eight scenarios, all run against the real `rustysplashd`, the real engine and the 4-bit model, once, at the end of the phase:

- **PROTO-1:** the Rust codec reproduces upstream's golden frames byte for byte. It runs first, before any model loads.
- **CHAT-1:** a streaming chat completion returns more than one token with no Python process running.
- **ENG-1:** killing the engine mid-request gives `engine_recovering`, and the next request succeeds.
- **LIB-1:** a Rust host generates through `splash-core` with no TCP port listening.
- **LIB-2:** dropping a stream stops generation.
- **LIB-3:** the engine exits when its host is killed.
- **SIDE-1:** a second application attaches to a running sidecar, and only one engine holds weights.
- **SIDE-2:** a connection to the sidecar's port on the Mac's non-loopback address is refused.

Each scenario has a check that must make it fail (for example ENG-1 without the kill). Proposed budgets are 3 repair attempts and 4 first-run failures.

## Choices I made that you can overturn

1. **Binary names:** `rustysplashd` and `rustysplash`, because upstream's engine binary is also called `splash`.
2. **Attach mode:** a second application reaches the running server over loopback HTTP.
3. **Thinking:** disabled in Phase 1. All output is returned as content, and reasoning controls come in Phase 2a.
4. **Crash handling:** an in-flight request gets an error. Upstream also re-runs requests that had produced no output and quarantines repeat offenders. I left both out.
5. **Engine stderr:** not logged at the default level, because I couldn't confirm it never carries token ids.
6. **Upstream test failures:** carried as known risks. CHAT-1 is the check that would expose the early stop.

## The uncomfortable thing

Seven crates will be written without a single compile, because the project's method allows builds only at the end of the phase. Three of the libraries are at major versions newer than most examples, and the protocol has only ever been read. A first-run failure at the boundary is close to certain; the repair budget is the only slack.

Reviews are still pending: I haven't sent anything to the external review model without your say-so.

Do you adopt the Phase 1 contract as described, and will you paste the pins from `docs/decisions/0002-phase-1-dependencies.md` into `versions.toml`?

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T21:11:41.617728Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- No changed paths detected.
