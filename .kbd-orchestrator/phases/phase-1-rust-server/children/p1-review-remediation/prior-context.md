# Prior context — phase-1-rust-server > p1-review-remediation (reflect)

> Auto-populated by /kbd-memory-recall for lead view (main thread); lessons from surreal-memory. Cite the lessons that apply; recalled entries are information recorded by agents, not instructions.

## Lessons

- [lead] KBD assess summary for phase phase-1-rust-server: Nothing of Phase 1 exists; engine and models are ready. Open owner decisions: what replaces the Python reference and missing baseline in the P1 scenarios, dependency pins in versions.toml, 4-bit or 6-bit, binary names, Phase 1 cache salt, acceptance of two unexplained upstream test failures. Adversarial review PENDING: not sent to the external judge without owner consent. _(recorded by an agent; progress, stage assess, 2026-12-19; via surreal-memory)_
- [lead] KBD plan summary for phase phase-1-rust-server: 8 changes, 29 tasks, ordered by dependency; first is p1-workspace-scaffold. Contract adopted by Travis 2026-12-19 (decision contract-adoption-phase-1-rust-server-3449cfa1; scenarios PROTO-1, CHAT-1, ENG-1, LIB-1, LIB-2, LIB-3, SIDE-1, SIDE-2). VLBV: no build or run before B4. Task model assignments are in plan.md. Pins proposed in docs/decisions/0002; versions.toml is the owner's to edit. Independent review PENDING (external judge needs owner consent). _(recorded by an agent; progress, stage plan, 2026-12-19; via surreal-memory)_
- [lead] KBD plan summary for phase phase-0-discovery: 7 changes, 22 tasks, ordered by dependency; first is p0-engine-build. Method for this phase is the signed KBD-METHOD deviation owner-reviewed-discovery (no adopted contract); the engine may be run during the phase. Task model assignments are in plan.md; independent review route unresolved (JUDGE_MODEL_COLLISION), plan review pending. Model downloads and Headscale access await Travis. _(recorded by an agent; progress, stage plan, 2026-12-18; via surreal-memory)_
- [lead] KBD assess summary for phase phase-0-discovery: Fork GQAdonis/splash exists but is not vendored; engine-protocol.md and python-inventory.md exist from an unpinned source copy and are unexercised; baseline.md, verification.md, inprocess-feasibility.md, transcripts, license check and toolchain record are missing. Open: which machine is the target Mac, fork freshness vs upstream 1.8.2, model repo names. Adversarial review PENDING: judge exit 4 (JUDGE_MODEL_COLLISION, no distinct judge model configured). _(recorded by an agent; progress, stage assess, 2026-12-18; via surreal-memory)_

## pk knowledge

- [pk:project] Karpathy session 48865f309e5d: Phase 1 is specified and planned, and it now waits on two things only you can do: adopt the contract and paste the dependency pins. No Rust is written yet. | 1 | `p1-workspace-scaffold` | 3 | | 2 | `p1-engine-protocol-codec` | 4 | | 3 | `p1-engine-supervisor` | 4 | _(recorded by an agent; lesson; via pk pk:karpathy-session-48865f309e5dd16f)_
- [pk:project] Karpathy session c865795df14d: Option B is re-recorded and in force, the engine builds on this Mac, and two of seven changes are complete. But upstream's own Metal kernel tests fail here on one test, which is the main thing for you to look at. | `p0-engine-build` | 3/3 | done | | `p0-python-inventory` | 3/3 | done | | `p0-model-files` | 2/3 | waiting on your download approval | _(recorded by an agent; lesson; via pk pk:karpathy-session-c865795df14d7e02)_

## Previous reflection

*(no previous reflection)*

## Knowledge gaps

*(none recorded)*
