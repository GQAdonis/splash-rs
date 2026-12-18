ASSESSMENT: phase-0-discovery
Project: splash-rs (RustySplash)
Date: 2026-12-18
Codebase baseline: no product code (a 3-line `src/main.rs` Cargo skeleton); two of the four Phase 0 discovery documents exist, written from an uploaded copy of the Splash source and not yet checked against a running engine.
Cross-tool progress: none (progress.json shows 0 of 0, no changes recorded)

## Outcome and value

Phase 0 exists so that every later phase builds on facts from the Splash fork and on numbers from the real Mac, instead of on documentation that predates Qwen4 (plan Section 8, Phase 0 "Value"). The user-visible result is a decision-ready record: Travis can read four documents and know whether the planned design (D2, supervised child process) holds, how fast unmodified Splash is on the target Mac, and whether the in-process path (D8) is open.

## IMPLEMENTATION STATUS (by Phase 0 goal)

- G1 fork and vendor: PARTIAL — the fork `GQAdonis/splash` already exists (confirmed by Travis 2026-12-18; `gh repo view` shows it is a fork of `incoai/splash`). It is not yet vendored: no `vendor/` directory and no `.gitmodules`. No new fork is needed.
- G2 build the engine, record toolchain: MISSING — nothing built. Observed on this machine: Xcode 27.2 (build 27B48), cargo 1.100.1, Apple M1 Max, 64 GB. Whether this machine is the target Mac is UNKNOWN. `docs/decisions/0001-toolchain.md` is reserved and not written.
- G3 engine-protocol.md: PARTIAL — exists (314 lines). Status line in the file: "documented from source, not yet exercised against a running engine." It lists 7 open items (status JSON schema v8, image pixel byte formula, mask bit order, unfingerprinted fields, process-hop cost, full serve-native option list, version-mismatch behavior). It was written from an uploaded copy at `/mnt/project-files/splash`, not from the pinned fork commit.
- G4 python-inventory.md: PARTIAL — exists (140 lines), same source caveat. Several entries are labelled [G] (guess) and it lists 4 open questions.
- G5 baseline.md: MISSING — needs the target Mac, the engine build and the Qwen4-35B-A3B MLX 6-bit file (4-bit beside it). Exact Hugging Face repository names are still owed (decision 2).
- G6 reference transcripts: MISSING — needs a running upstream server.
- G7 verification.md: MISSING — the plan marks [V] items at lines 86, 120, 172, 394, 399, 538, 553 and 555. Lines 86, 120 and 172 have answers in the two existing documents but are not recorded in verification.md. Lines 394 (Headscale peer identity, client variant), 399 (SSD cache namespacing by salt), 538 (decode lanes), 553 and 555 (parking-lot fairness and streaming) are open.
- G8 DFlash2 draft model licenses: MISSING.
- G9 inprocess-feasibility.md: MISSING — engine-protocol.md section 9 note 4 has a hint only ("looks feasible", marked [inf]), not a finding.
- Bonus (not a Phase 0 goal): `docs/discovery/uar-integration.md` exists (195 lines) and backs decision 11 and the Phase 2 split.

## CROSS-TOOL PROGRESS

NONE — no cross-tool activity recorded.

## SPEC GAP SUMMARY

- Source of record mismatch: both existing documents cite an uploaded source copy, not a commit of `GQAdonis/splash`. Project rule: where source and plan disagree the source wins, so the documents need re-checking against the pinned submodule commit, and the commit hash recorded.
- Fork freshness UNKNOWN: whether `GQAdonis/splash` is level with upstream release 1.8.2 was not checked in this assessment.
- `openspec/specs/` is empty and there are no changes under `openspec/changes/`. Phase 0 work has no OpenSpec change yet.
- Target Mac UNKNOWN: the plan says "the target Mac"; no document names the machine. Baseline numbers from the wrong machine would mislead every later phase.
- Root `Cargo.toml` is a single package named `splash-rs`, not the planned workspace. That is Phase 1 work; it is noted, not a Phase 0 gap.
- Upstream's root Makefile imports `server.server` (Python) as a build check (python-inventory.md, risk 7). Building "the engine target only" needs confirming against the real Makefile, since the project forbids changing upstream's build.

## BUILD HEALTH

- build check: UNKNOWN — no boundary result exists and none was run (VLBV: checks run only at B4).
- known violations: NONE recorded.
- test coverage: NONE — no scenarios under `features/` yet; Phase 0 produces documents and measurements, not product code.

## CONSTRAINT CHECK

- AGENTS.md violations: NONE found. No product code, no Python added, `vendor/splash` absent so nothing modified.
- constraints.md violations: NONE found. Warning `toolchain-record` is open (0001-toolchain.md not written).

## GOAL PROGRESS

- G1 fork and vendor: PARTIAL — fork exists, submodule not added.
- G2 engine build and toolchain record: NOT MET.
- G3 engine-protocol.md: PARTIAL — written from source, 7 open items, not exercised.
- G4 python-inventory.md: PARTIAL — written from source, guesses and 4 open questions remain.
- G5 baseline.md: NOT MET.
- G6 reference transcripts: NOT MET.
- G7 verification.md: NOT MET.
- G8 draft model licenses: NOT MET.
- G9 inprocess-feasibility.md: NOT MET.
- Exit: PARTIAL — 2 of 4 discovery documents exist; D2 is confirmed from source only; baseline not recorded; Travis has reviewed Section 11 (decisions 0000, accepted 2026-12-18), so that exit condition is MET.

## Adopted-outcome contract inputs

- User operation: Travis reads the four discovery documents and the toolchain record and decides whether Phase 1 can start as planned.
- Observed baseline: two documents exist from an unpinned source copy; fork exists; nothing built, nothing measured. UNKNOWN: target Mac identity, fork freshness, model repository names, whether the engine target builds without Python, all performance numbers.
- Desired observable result: `vendor/splash` pinned to a fork commit; engine built with its own Makefile; `engine-protocol.md`, `python-inventory.md`, `baseline.md`, `verification.md`, `inprocess-feasibility.md` complete with each claim marked read, measured or unverified; reference transcripts stored; license finding recorded; D2 confirmed or flipped; D8 finding of go, no-go or needs-upstream-change.
- Supported environments: one Apple-silicon Mac (the target), macOS with Xcode 26 or later and Metal tools.
- Required safety checks: nothing under `vendor/splash` modified; no prompt or completion content in logs (reference transcripts must use synthetic prompts); no secrets committed; no Python added to this repository.
- Exclusions and deferred: all product code (Phase 1 onward), the workspace scaffold, any C ABI work (Phase 8, gated on D8).
- Risk acceptance: NOT RECORDED — owner decision.
- Decision owner: Travis James.
- Adoption status: the goals come from the plan's Phase 0 section and decisions 0000, which Travis accepted. No adopted-contract.json exists for this phase yet; method-context reports "needs a resolvable canonical phase" (the KBD runtime is in legacy mode, runtimeInitialized false).

## Lessons recalled that apply

- "External integrations require at least one real-service test" — applies directly: the two existing documents are source readings. Each open item should be settled against a running engine before Phase 1 depends on it.
- "Discover test environment state instead of encoding checkout assumptions" — applies to the submodule: later scenarios must not assume `vendor/splash` is initialized.
- "Preserve production evidence in dated review folders" — applies to the baseline and reference transcripts: store each run in a dated folder with a README.
- "Ask once at phase boundary for operator-only actions" — applies to model downloads and benchmark runs on the target Mac.

## Knowledge gaps

None recorded in prior-context.md.

## Value scenario candidates (proposals, not adopted)

1. Engine builds from the pinned fork with its own Makefile on the target Mac, with no file under `vendor/splash` changed. Source: plan Phase 0 step 1. Reason now: every other step depends on it. Likelihood of trouble: UNKNOWN (Makefile imports Python).
2. A captured frame from the running engine matches the layout in engine-protocol.md and the golden file. Source: engine-protocol.md section 9 note 2. Reason now: Phase 1 codec depends on it.
3. Baseline table filled for 1, 2, 4 and 8 concurrent requests at short, 32K and 128K prompts. Source: plan Phase 0 step 4.
4. Rare-critical: a protocol version mismatch makes the engine exit with code 76 (engine-protocol.md open item 7).
Rejected or deferred: any scenario exercising Rust product code (Phase 1).

## The uncomfortable thing

The two finished-looking documents are the least verified part of this phase. They read well and total 454 lines, but neither was checked against the fork that will be vendored or against a running engine, and D2 is called "confirmed" on that basis. If the fork differs from the uploaded copy, Phase 1 would be built on a protocol description that is wrong in ways that surface as hung requests.

## Update, 2026-12-18 (after the assessment was first written)

Facts settled since the sections above were written. Where this section and an earlier one disagree, this section is current.

- Target Mac: this machine, an Apple M1 Max (32 GPU cores, 64 GB, macOS 26.7.4, Xcode 27.2). Stated by Travis.
- Fork freshness: `GQAdonis/splash` `main` was identical to `incoai/splash` at release 1.8.2 (0 ahead, 0 behind).
- Blocking finding: upstream Splash refuses GPU families below 9 (M3) at startup, and the M1 Max is family 7. Upstream cannot run on the target Mac.
- Decision (Travis): vendor the M1/M2 variant. Recorded in `docs/decisions/0000-section-11-decisions.md`, follow-on decision "engine source is the M1/M2 fork of Splash".
- G1 fork and vendor: DONE. `vendor/splash` is a submodule of `GQAdonis/splash`, branch `m1-1.8.2`, pinned to `4e1b206c`.
- G2 build: still NOT MET, and now has a named prerequisite: the Metal Toolchain is not installed (`xcrun metal` reports it missing).
- G3 and G4: the existing documents are stale as well as unexercised. They describe protocol version 18; the pinned commit and upstream 1.8.2 are both version 20. Redo both against `vendor/splash`.
- New risk for G5: display-stall aborts of long GPU commands on M1/M2, reported in upstream issue #131. The M1 fork bounds command time; verify at 32K and 128K prompts.
- New standing risk: the M1 path depends on a fork that upstream has not accepted.
- A local compile probe of the kernels on this GPU was attempted and blocked by the permission check, so no local evidence exists yet that the kernels run here.

ASSESSMENT COMPLETE
