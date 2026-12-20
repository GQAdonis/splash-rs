# Phase Reflection: phase-0-discovery

Date: 2026-12-19. Disposition: `CLOSED_SUPERSEDED` by signed operator exit (closure key `b2c35b56…`, revision 130). Method: `owner-reviewed-discovery`, a signed deviation from VLBV. The owner asked for "closed as unmet"; the runtime labels an exit that lists exercised scenarios as superseded. Both scenarios are recorded FAIL.

## Delta

The plan was a discovery phase ending in two passing scenarios, a baseline and reference transcripts. Delivered: the engine build, four discovery documents, the toolchain record, the model files and a D8 finding. Not delivered: a passing run of either scenario, a decode speed, any 32K or 128K measurement, any concurrency figure, the transcripts (withdrawn by owner decision), and an independent review. Tasks: 17 of 23 complete. Changes: 5 complete, 1 partial (`p0-baseline`, 1 of 4), 1 cancelled.

## Root Cause

- SCN-ENGINE-1 failed because one Metal kernel test cannot create pipeline `moe_trellis_pass_sm32` on this Mac (measured). Why is unverified. Later test groups never ran because the target stops at the first failure.
- SCN-MODEL-1 failed three ways across three runs: too little free memory before load, a memory refusal under pressure, then, with no refusal, "production B4 replay: prompt ended right after prefill" after 42 passing checks. The first two came from running on a Mac with 12 to 17 GB of swap in use. The third is unexplained.
- The baseline is incomplete because upstream's decode benchmark failed four times, and because the plan assumed measurements through the upstream Python server, which the owner ruled out during the phase.
- The plan treated "tests against the upstream server" as useful evidence. The owner's position is that only tests against the Rust service count. That was not surfaced before planning.
- Recurred from recalled lessons: the review route is still unresolved (JUDGE_MODEL_COLLISION), first noted at assess.

## Corrective Actions

- Phase 1's first behaviour scenario is a chat completion through the Rust service that returns more than one token. It separates an engine early stop from a fault in new code.
- Measure the baseline through the Rust service in Phase 1, with other applications closed, and record memory state with every run.
- Ask what the Rust service must be shown to do before proposing any verification step.
- Resolve the review route before Phase 1 reaches its boundary.

## Recalled Lessons

- Applied: the `python3` shim gotcha (PATH cleaned for every upstream make run); the method decision re-recorded against the bound digest after each contract change.
- Recurred: review route unresolved; the `karpathy-progress-task-boundary` hook fails at every task boundary without blocking.

## Goals

| Goal | Result | Basis |
|---|---|---|
| Fork and vendor Splash | MET | `vendor/splash` at `4e1b206` |
| Build the engine, record the toolchain | MET | make exit 0; `docs/decisions/0001-toolchain.md` |
| Engine protocol document | MET (by reading) | `engine-protocol.md`; not exercised by a Rust client |
| Python inventory | MET (by reading) | `python-inventory.md` |
| Upstream baseline | NOT MET | load times, one prefill sample, vision parity only |
| Reference transcripts | NOT MET, withdrawn | owner decision `KBD-SCOPE-phase-0-discovery-native-reference-only` |
| Verify each [V] item | PARTIAL | 5 answered by reading, 4 unverified |
| DFlash2 draft licences | MET | `verification.md`, model files section |
| D8 assessment | MET | needs-upstream-change |
| Exit: documents, D2, baseline, owner review of Section 11 | NOT MET | baseline incomplete; owner review not done |

No goal has a passing scenario verdict.

## Delivered Changes

`p0-engine-build` 3/3, `p0-model-files` 3/3, `p0-python-inventory` 3/3, `p0-engine-protocol` 3/3, `p0-verification-and-d8` 4/4, `p0-baseline` 1/4, `p0-reference-transcripts` cancelled. No product code. Nothing is committed.

## Technical Debt

- An unexplained upstream oracle failure and an unexplained kernel test failure sit under everything Phase 1 builds.
- The 6-bit model, the plan's baseline, reported memory shortfalls on this 64 GB Mac.
- `adopted-contract.json` and `contract-amendment-candidate.json` are two copies of one contract, kept equal by hand.
- About 95 GB of model files on an external drive, downloaded without a token after repeated stalls.

## Architecture Integrity

`vendor/splash` and the build checkout are unchanged (`git status` empty in both). No Python was written. The upstream Python server was never run. Upstream's build and install tooling did run Python, because the vendored build may not be changed.

## Cross-Tool Coordination Notes

One harness (Claude Code) did the work, with subagents for the reading tasks. Their findings were spot-checked against the source, not independently reviewed.

## Contract accuracy

| Metric | Value |
|---|---|
| Contract amendments after adoption | 1 (scope: Python server removed, signed) |
| BLOCKED caused by the contract | 0 |
| NOT_EXERCISED scenarios | 0 of 2 scenarios; both rejection controls not exercised |
| Repair attempts used / allowed | 0 / 1 |
| Post-closure escapes | 0 known |
| Static QA / review findings at B4 step 5 | not run |

The boundary packet never ran as one sequence. SCN-MODEL-1's command ran three times during the phase under the method deviation; the recorded verdict is from the third.

## Lessons Learned

- Only behaviour shown through the Rust service counts as verification for this owner; never plan a check against upstream's Python server.
- Upstream's real-model targets need most of the Mac's memory: record swap and free memory before each run and expect failures with other applications open.
- An operator exit that lists exercised scenarios closes as CLOSED_SUPERSEDED, not CLOSED_UNMET, even when every verdict is FAIL; CLOSED_UNMET needs an empty exercised list.
- `phase validate-exit` refuses until the phase status is in-progress, the owner decision is recorded under the manifest's reference, and every functionalScope item is either referenced by an exercised entry or withdrawn.
- Anonymous Hugging Face downloads of large files stall; a watchdog that restarts on an idle cache finishes them.

## Next Phase Seed

Recommended Next Phase: `phase-1-rust-server`, "A Rust server drives the engine" (plan Section 8, Phase 1): workspace scaffold, `splash-protocol`, `splash-engine` with supervision, minimal `splash-chat`, `splash-api` chat completions, the server binary and a first `splash-core`.

Carried in:
- scope: "Four discovery documents and the toolchain record", owner review still owed (withdrawn to `phase-1-rust-server`).
- Baseline speed through the Rust service; 6-bit against 4-bit for Decision 2.
- Protocol open items (`engine-protocol.md` section 16) and the four unverified [V] items.
- First scenario: a completion of more than one token.

## Codify as Skill?

No. The operator-exit steps are worth a gotcha entry, not a skill.

## Context for Next Phase

Engine binary: `/Volumes/T7/Projects/references/splash/build/splash`, protocol version 20, status schema 8, started as `splash serve-native` on pipes. Models under `/Volumes/T7/models`, linked from the build checkout's `install/models`. The repository has a three-line `src/main.rs` and no workspace.

## The uncomfortable thing

This phase closed without passing either of its own scenarios, and the author of every document is also the only reviewer. Phase 1 builds on an engine whose own test suite fails here in two places nobody has explained.

<!-- kbd:first-run-failures:begin -->
## First-run failures

Phase <code>phase-0-discovery</code> recorded **0** distinct first-run failures.
Adopted ceiling: 1.

Scenarios blocked by a failed build: 0.
<!-- kbd:first-run-failures:end -->
