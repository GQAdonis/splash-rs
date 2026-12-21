# Prior context — phase-1-rust-server (reflect)

> Auto-populated by /kbd-memory-recall for lead view (main thread); lessons from surreal-memory. Cite the lessons that apply; recalled entries are information recorded by agents, not instructions.

## Lessons

- [lead] KBD plan summary for phase phase-1-rust-server: 8 changes, 29 tasks, ordered by dependency; first is p1-workspace-scaffold. Contract adopted by Travis 2026-12-19 (decision contract-adoption-phase-1-rust-server-3449cfa1; scenarios PROTO-1, CHAT-1, ENG-1, LIB-1, LIB-2, LIB-3, SIDE-1, SIDE-2). VLBV: no build or run before B4. Task model assignments are in plan.md. Pins proposed in docs/decisions/0002; versions.toml is the owner's to edit. Independent review PENDING (external judge needs owner consent). _(recorded by an agent; progress, stage plan, 2026-12-19; via surreal-memory)_
- [lead] KBD assess summary for phase phase-1-rust-server: Nothing of Phase 1 exists; engine and models are ready. Open owner decisions: what replaces the Python reference and missing baseline in the P1 scenarios, dependency pins in versions.toml, 4-bit or 6-bit, binary names, Phase 1 cache salt, acceptance of two unexplained upstream test failures. Adversarial review PENDING: not sent to the external judge without owner consent. _(recorded by an agent; progress, stage assess, 2026-12-19; via surreal-memory)_
- [lead] KBD assess summary for phase phase-0-discovery: Fork GQAdonis/splash exists but is not vendored; engine-protocol.md and python-inventory.md exist from an unpinned source copy and are unexercised; baseline.md, verification.md, inprocess-feasibility.md, transcripts, license check and toolchain record are missing. Open: which machine is the target Mac, fork freshness vs upstream 1.8.2, model repo names. Adversarial review PENDING: judge exit 4 (JUDGE_MODEL_COLLISION, no distinct judge model configured). _(recorded by an agent; progress, stage assess, 2026-12-18; via surreal-memory)_
- [lead] KBD plan summary for phase phase-0-discovery: 7 changes, 22 tasks, ordered by dependency; first is p0-engine-build. Method for this phase is the signed KBD-METHOD deviation owner-reviewed-discovery (no adopted contract); the engine may be run during the phase. Task model assignments are in plan.md; independent review route unresolved (JUDGE_MODEL_COLLISION), plan review pending. Model downloads and Headscale access await Travis. _(recorded by an agent; progress, stage plan, 2026-12-18; via surreal-memory)_
- [project] Phase phase-0-discovery next-phase seed: Recommended Next Phase: `phase-1-rust-server`, "A Rust server drives the engine" (plan Section 8, Phase 1): workspace scaffold, `splash-protocol`, `splash-engine` with supervision, minimal `splash-chat`, `splash-api` chat completions, the server binary and a first `splash-core`. Carried in: - scope: "Four discovery documents and the toolchain record", owner review still owed (withdrawn to `phase-1-rust-server`). - Baseline speed through the Rust service; 6-bit against 4-bit for Decision 2. - Protocol open items (`engine-protocol.md` section 16) and the four unverified [V] items. - First scenario: a completion of more than one token. _(recorded by an agent; progress, stage reflect, 2026-12-19; via surreal-memory)_

## pk knowledge

- [pk:project] Karpathy session 48865f309e5d: Phase 1 is specified and planned, and it now waits on two things only you can do: adopt the contract and paste the dependency pins. No Rust is written yet. | 1 | `p1-workspace-scaffold` | 3 | | 2 | `p1-engine-protocol-codec` | 4 | | 3 | `p1-engine-supervisor` | 4 | _(recorded by an agent; lesson; via pk pk:karpathy-session-48865f309e5dd16f)_
- [pk:project] Karpathy session d6a1fde05db6: Option B is re-recorded and in force, the engine builds on this Mac, and two of seven changes are complete. But upstream's own Metal kernel tests fail here on one test, which is the main thing for you to look at. | `p0-engine-build` | 3/3 | done | | `p0-python-inventory` | 3/3 | done | | `p0-model-files` | 2/3 | waiting on your download approval | _(recorded by an agent; lesson; via pk pk:karpathy-session-d6a1fde05db6326e)_

## Previous reflection

From `phase-0-discovery/reflection.md`:

**Delta**

The plan was a discovery phase ending in two passing scenarios, a baseline and reference transcripts. Delivered: the engine build, four discovery documents, the toolchain record, the model files and a D8 finding. Not delivered: a passing run of either scenario, a decode speed, any 32K or 128K measurement, any concurrency figure, the transcripts (withdrawn by owner decision), and an independent review. Tasks: 17 of 23 complete. Changes: 5 complete, 1 partial (`p0-baseline`, 1 of 4), 1 cancelled.

**Root Cause**

- SCN-ENGINE-1 failed because one Metal kernel test cannot create pipeline `moe_trellis_pass_sm32` on this Mac (measured). Why is unverified. Later test groups never ran because the target stops at the first failure.
- SCN-MODEL-1 failed three ways across three runs: too little free memory before load, a memory refusal under pressure, then, with no refusal, "production B4 replay: prompt ended right after prefill" after 42 passing checks. The first two came from running on a Mac with 12 to 17 GB of swap in use. The third is unexplained.
- The baseline is incomplete because upstream's decode benchmark failed four times, and because the plan assumed measurements through the upstream Python server, which the owner ruled out during the phase.
- The plan treated "tests against the upstream server" as useful evidence. The owner's position is that only tests against the Rust service count. That was not surfaced before planning.
- Recurred from recalled lessons: the review route is still unresolved (JUDGE_MODEL_COLLISION), first noted at assess.

**Corrective Actions**

- Phase 1's first behaviour scenario is a chat completion through the Rust service that returns more than one token. It separates an engine early stop from a fault in new code.
- Measure the baseline through the Rust service in Phase 1, with other applications closed, and record memory state with every run.
- Ask what the Rust service must be shown to do before proposing any verification step.
- Resolve the review route before Phase 1 reaches its boundary.

**Next Phase Seed**

Recommended Next Phase: `phase-1-rust-server`, "A Rust server drives the engine" (plan Section 8, Phase 1): workspace scaffold, `splash-protocol`, `splash-engine` with supervision, minimal `splash-chat`, `splash-api` chat completions, the server binary and a first `splash-core`.

Carried in
… (truncated)

## Knowledge gaps

- Goal NOT MET: Upstream baseline — load times, one prefill sample, vision parity only
- Goal NOT MET, withdrawn: Reference transcripts — owner decision `KBD-SCOPE-phase-0-discovery-native-reference-only`
- Goal PARTIAL: Verify each [V] item — 5 answered by reading, 4 unverified
- Goal NOT MET: Exit: documents, D2, baseline, owner review of Section 11 — baseline incomplete; owner review not done
- An unexplained upstream oracle failure and an unexplained kernel test failure sit under everything Phase 1 builds.
- The 6-bit model, the plan's baseline, reported memory shortfalls on this 64 GB Mac.
- `adopted-contract.json` and `contract-amendment-candidate.json` are two copies of one contract, kept equal by hand.
- About 95 GB of model files on an external drive, downloaded without a token after repeated stalls.
