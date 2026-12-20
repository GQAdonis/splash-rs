PLAN: phase-0-discovery
Project: splash-rs (RustySplash)
Date: 2026-12-18
OpenSpec available: YES (2.3.0, pack pin; `spec-driven` schema)
Changes to implement: 7
Approved by Travis: 2026-12-18 ("Start the plan"), after reviewing the plan summary.

## Outcome and value

Actor: Travis, deciding whether Phase 1 (the Rust server) can start.
Outcome: four discovery documents and a toolchain record that describe the pinned M1 engine (`vendor/splash` at `4e1b206c`) and give numbers measured on this M1 Max.
Why it matters: every later phase is built from these documents. The two that exist describe protocol version 18; the engine is version 20. No number has been measured on this Mac.

## Business rules

| Rule | Condition | Expected outcome | Evidence so far | Exceptions | Unresolved |
|---|---|---|---|---|---|
| R1 | The engine is built for Phase 0 | It is built from the pinned commit with upstream's Makefile, and `vendor/splash` is unchanged | Submodule pinned in PR #7; Metal Toolchain 32023.922 installed | Built in the references checkout, as Travis asked | Whether the M1 kernels compile here |
| R2 | A document states a fact about the engine | The fact is marked read, measured or unverified | Assessment found both existing documents unexercised | none | none |
| R3 | The baseline is recorded | Numbers come from the unmodified engine and upstream's own server on this Mac | Plan Section 8, Phase 0; decision 2 | A failed run is recorded as a failure, not left blank | Whether the 6-bit file loads |
| R4 | A transcript is captured | It uses synthetic prompts only | Project rule: never log prompt content | Generated text is kept in transcripts because it is the reference | Which Section 9 scenarios upstream supports |
| R5 | The source disagrees with the plan | The source wins and the difference is recorded in `verification.md` | AGENTS.md | none | none |
| R6 | Phase 0 ends | D2 is confirmed or flipped, and Travis has reviewed the result | Plan line 734 | none | none |

## Lessons applied

- "Require spec deltas before accepting /kbd-plan OpenSpec changes": each of the 7 changes has a spec delta and passes `openspec validate --strict`.
- "Preserve production evidence in dated review folders": raw benchmark output and transcripts go in dated folders with a README; nothing is overwritten.
- "External integrations require at least one real-service test": the Headscale item is marked unverified unless it is tried against the real server.

CHANGE LIST (ordered)
1. p0-engine-build: Build the pinned M1 engine and record the toolchain
   - Scope: docs
   - Depends on: NONE
   - Recommended agent: Claude Code, role engine-integration-engineer
   - Est. complexity: M
   - Complexity score: Medium
   - Model class: frontier
   - Customer value: HIGH
   - Details: Nothing in Phase 0 that needs a running engine can start until the pinned M1 engine builds on this Mac, and the project has no record of the toolchain that built it.

2. p0-model-files: Identify model files and their licenses
   - Scope: docs
   - Depends on: NONE
   - Recommended agent: Claude Code, role inference-performance-engineer
   - Est. complexity: S
   - Complexity score: Low
   - Model class: frontier
   - Customer value: MEDIUM
   - Details: Decision 2 names the baseline model by family and quantisation only. Phase 0 must confirm the exact repositories and whether the DFlash2 drafts may be redistributed inside another application.

3. p0-engine-protocol: Rewrite the engine protocol record against the pinned engine
   - Scope: docs
   - Depends on: p0-engine-build
   - Recommended agent: Claude Code, role engine-integration-engineer
   - Est. complexity: L
   - Complexity score: High
   - Model class: frontier
   - Customer value: HIGH
   - Details: `docs/discovery/engine-protocol.md` describes protocol version 18 from an older source copy and has 7 open items. The pinned engine is version 20. Phase 1 builds `splash-protocol` from this document, and decision D2 depends on it.

4. p0-python-inventory: Redo the Python inventory against the pinned engine
   - Scope: docs
   - Depends on: NONE
   - Recommended agent: Claude Code, role api-gateway-engineer
   - Est. complexity: M
   - Complexity score: Medium
   - Model class: frontier
   - Customer value: MEDIUM
   - Details: `docs/discovery/python-inventory.md` was written from an older copy and has 4 open questions. It is the list of everything Rust must replace, so gaps become missing work in Phases 1 to 3.

5. p0-baseline: Record the upstream baseline on the target Mac
   - Scope: docs
   - Depends on: p0-engine-build, p0-model-files
   - Recommended agent: Claude Code, role inference-performance-engineer
   - Est. complexity: L
   - Complexity score: High
   - Model class: frontier
   - Customer value: HIGH
   - Details: The project goal is multi-user serving at single-user engine speed. Without numbers from the unmodified engine on this M1 Max there is nothing to compare Phase 1 against, and decision 2 cannot be closed.

6. p0-reference-transcripts: Capture reference transcripts from the upstream server
   - Scope: docs
   - Depends on: p0-engine-build, p0-model-files
   - Recommended agent: Claude Code, role verification-engineer
   - Est. complexity: M
   - Complexity score: Medium
   - Model class: frontier
   - Customer value: MEDIUM
   - Details: Phase 2a claims Chat Completions parity with upstream. Parity needs recorded upstream behavior to compare against.

7. p0-verification-and-d8: Answer the verification items and assess the in-process path
   - Scope: docs
   - Depends on: p0-engine-protocol, p0-python-inventory, p0-baseline
   - Recommended agent: Claude Code, role rust-architect
   - Est. complexity: M
   - Complexity score: Medium
   - Model class: frontier
   - Customer value: MEDIUM
   - Details: The plan marks 11 items as needing verification and parks Phase 8 behind a D8 gate. Travis needs both answered to decide whether Phase 1 starts.

## Task model assignments

| Phase path | Change ID | Backend task ID | Requirements | Provider/model | Reasoning effort | Rationale and dated evidence | Harness and route | Worker launch and handoff | Native alternative | Availability and verification | Prerequisites |
|---|---|---|---|---|---|---|---|---|---|---|---|
| phase-0-discovery | p0-engine-build | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-engine-build | 1.2 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-engine-build | 1.3 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-model-files | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-model-files | 1.2 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-model-files | 1.3 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | Model download approved by Travis |
| phase-0-discovery | p0-engine-protocol | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-engine-protocol | 1.2 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-engine-protocol | 1.3 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `engine-integration-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-python-inventory | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `api-gateway-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-python-inventory | 1.2 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `api-gateway-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-python-inventory | 1.3 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `api-gateway-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-baseline | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-baseline | 1.2 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | Model download approved by Travis |
| phase-0-discovery | p0-baseline | 1.3 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | Model download approved by Travis |
| phase-0-discovery | p0-baseline | 1.4 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `inference-performance-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | Model download approved by Travis |
| phase-0-discovery | p0-reference-transcripts | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `verification-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-reference-transcripts | 1.2 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `verification-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | Model download approved by Travis |
| phase-0-discovery | p0-reference-transcripts | 1.3 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `verification-engineer` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-verification-and-d8 | 1.1 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `rust-architect` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-verification-and-d8 | 1.2 | Runs upstream tools on the one GPU; long; must be serialized | Anthropic claude-fable-5-2 | Session setting, not overridden | Needs the engine and model facts gathered in this session (2026-12-18) | Claude Code, native | Lead session, applying the `rust-architect` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-verification-and-d8 | 1.3 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `rust-architect` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |
| phase-0-discovery | p0-verification-and-d8 | 1.4 | Reads source and writes a document; large context; no execution | Anthropic claude-fable-5-2 | Session setting, not overridden | This session read the pinned source and the M1 fork on 2026-12-18 | Claude Code, native | Lead session, applying the `rust-architect` role instructions in `.claude/agents/`; results into the named document | claude-opus-5-5 | Model verified (this session runs on it); role agent listed, not yet invoked | none |

Independent review at the phase boundary is not assigned: the judge dispatcher reported JUDGE_MODEL_COLLISION during assess, so no second model is configured. Route unresolved.

EXECUTION ROUND ORDER
Round 1: p0-engine-build, p0-model-files, p0-python-inventory
Round 2: p0-engine-protocol, p0-baseline, p0-reference-transcripts
Round 3: p0-verification-and-d8

Within a round, document writing can run side by side. Anything that uses the GPU runs one at a time.

## What runs, and when

- Document writing from source needs no execution.
- Steps that run something: the engine build, the model install, the benchmark runs, the server runs for open protocol items, and the transcript capture. Under this phase's method they run during the phase, in dependency order, one at a time.
- Command forms, read from `vendor/splash/docs/validate.md` and run in `/Volumes/T7/Projects/references/splash`: `make`; `make install MODEL=<repo>`; `make test-performance-real MODEL=<repo>`; `make benchmark-backend MODEL=<repo>`; `python3 dev/benchmarks/speed.py --engine splash http://127.0.0.1:8000/v1 --out <file>`; `dev/benchmarks/serving` for concurrency (flags not read yet).
- Verdict words: PASS, FAIL, BLOCKED, NOT_EXERCISED.

## Method for this phase: owner-reviewed discovery (deviation from VLBV)

Travis chose this on 2026-12-18 ("Use Option B as recommended"). It is recorded as a signed `KBD-METHOD` decision for `phase-0-discovery` only.

- Why: this phase produces documents and measurements, not generated code. The contract format needs a checking command and a rejection command with an exact exit code for every scenario, which this phase cannot state truthfully. Discovery also needs the engine run more than once.
- Cadence: no generated code exists in this phase. The unmodified vendored engine and upstream's own tools may be run during the phase, one run at a time on the GPU.
- Still required: Travis's approval before model downloads and before long benchmark runs; no change under `vendor/splash`; no product code; every claim marked read, measured or unverified.
- Acceptance: Travis reviews the four discovery documents and the toolchain record against the requirements in the seven OpenSpec changes.
- No `adopted-contract.json` is written for this phase. Later phases return to VLBV.

## Open decisions for Travis

- D-P0-1: settled, see above.
- D-P0-2: approve the model downloads (five repositories, tens of GB).
- D-P0-3: Headscale access for the peer identity item, or accept it as unverified.

## Deferred and cut

- No Cargo workspace, crate, C binding, desktop app, CI or docs site in this phase.
- Qwen3.8-Flash-Next is not in the baseline; decision 2 names Qwen4-35B-A3B, with Qwen3.8-27B measured for comparison with the M1 fork's reported figures.
- No comparison against other engines (llama.cpp, MLX).

## The uncomfortable thing

The plan assumes the M1 engine builds and runs on this Mac. Nothing has been run here: the one probe attempted was blocked. If change 1 fails, changes 3, 5 and 6 cannot produce measured results, and the project is back to the question of which Mac to use.

COMMANDS TO RUN
Already run (2026-12-18): `new change` for p0-engine-build, p0-model-files, p0-engine-protocol, p0-python-inventory, p0-baseline, p0-reference-transcripts, p0-verification-and-d8 through the managed OpenSpec runner; all pass `validate --strict`. The changes were written before the independent review, which is still pending; a review finding that changes scope means editing them.

PLAN COMPLETE
