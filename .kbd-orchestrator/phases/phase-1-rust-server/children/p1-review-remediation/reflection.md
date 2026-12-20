# Phase 1 review remediation

## Plan and delivery

A through H took nine tasks across eight changes, including one correction after independent source review. The original plan had eight tasks. The reviewer identified three high and three medium risks plus a lint risk. A failed wait can leave a process alive beyond shutdown. Counting that as success would undermine the single-engine guarantee. See execution.md for the correction and dependency-evidence.md for the source inventory.

## Goals

| Goal | Outcome |
| --- | --- |
| Implement the review scope | 8/8 changes, 9/9 tasks, one independent review |
| Establish service behavior | 0/8 exercised here. All eight returned to Phase 1 |
| Certify or publish | Neither claimed |

KBD-EXIT-p1-review-remediation-return-to-parent closed the child as CLOSED_UNMET by signed owner decision. No child verdict or fresh budget follows. The child budget class is unmetered. Wall time and tool use are incomplete. No generated code was executed by this child. No phase starts or parent execution follows from the signature.

## Contract accuracy

No child amendments. Eight unexercised scenarios and no B4 observations. Zero child repairs against a ceiling of three. Contract-caused blocks, B4 findings and post-closure escapes cannot be measured from this review.

## Recalled Lessons

The Phase 1 plan correctly placed acceptance in the parent. Earlier recall described an empty workspace and a Phase 0 exception. Both were historical. Reading the current binding prevented reuse of the retired exception.

## Root Cause

Discovery metadata can outlive the process that published it. The advisory lock now determines ownership. An exit code alone can also hide unrelated harness failures. The parent amendment addresses this evidence gap.

## Lessons

- Keep signed phase identity separate from a navigation cursor that can lose the active stage.
- Confirm exit and cleanup before treating a negative control as evidence.

## Codify as Skill?

No new skill proposed.

## Next Phase Seed

Each withdrawn item below returns to its signed destination. The parent must still exercise each scenario. The S1–S3 amendment is separate.

- scenario PROTO-1 → phase-1-rust-server
- scenario CHAT-1 → phase-1-rust-server
- scenario ENG-1 → phase-1-rust-server
- scenario LIB-1 → phase-1-rust-server
- scenario LIB-2 → phase-1-rust-server
- scenario LIB-3 → phase-1-rust-server
- scenario SIDE-1 → phase-1-rust-server
- scenario SIDE-2 → phase-1-rust-server
- scope The engine frame codec reproduces upstream's golden frames → phase-1-rust-server
- scope A user streams a chat completion through rustysplashd with no Python process running → phase-1-rust-server
- scope A killed engine yields engine_recovering and service resumes → phase-1-rust-server
- scope A Rust host generates text through splash-core with no TCP listener → phase-1-rust-server
- scope Dropping a stream stops generation in the engine → phase-1-rust-server
- scope A managed engine exits with its host → phase-1-rust-server
- scope A second application attaches to a running sidecar and one engine holds the weights → phase-1-rust-server
- scope A sidecar accepts loopback connections only → phase-1-rust-server

## First-run failures

No B4 run occurred in this child. No first-run failures were observed and the adopted ceiling is four. The automated reflection finalizer rejected the registered nested phase ID at its goal-context check. This section records the signed disposition directly. Automated finalization and its writeback remain unconfirmed.
