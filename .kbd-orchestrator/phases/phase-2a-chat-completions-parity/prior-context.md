# Prior context — phase-2a-chat-completions-parity (execute)

> Auto-populated by /kbd-memory-recall for lead view (main thread); lessons from surreal-memory. Cite the lessons that apply; recalled entries are information recorded by agents, not instructions.

## Lessons

- [lead] KBD assess summary for phase phase-2a-chat-completions-parity: The text path cannot carry tool identity, reasoning, grammar masks or pixels. Travis selected reviewed synthetic cases plus a real dependent place and weather run on isolated UAR 06c7a0e5 with Liter 0c0376b and configurable 128 MiB ingress with upstream aggregate and upload limits. Same-model isolated review (JUDGE_MODEL_COLLISION) warned about error envelopes and the Managed/Attach example, now documented in cases E and H. Fixture identities, additive error details, vision and PDF safety, budget and adoption remain open. _(recorded by an agent; progress, stage assess, 2026-12-21; via surreal-memory)_
- [lead] KBD assess summary for phase phase-1-rust-server: Nothing of Phase 1 exists; engine and models are ready. Open owner decisions: what replaces the Python reference and missing baseline in the P1 scenarios, dependency pins in versions.toml, 4-bit or 6-bit, binary names, Phase 1 cache salt, acceptance of two unexplained upstream test failures. Adversarial review PENDING: not sent to the external judge without owner consent. _(recorded by an agent; progress, stage assess, 2026-12-19; via surreal-memory)_
- [lead] KBD plan summary for phase phase-1-rust-server: 8 changes, 29 tasks, ordered by dependency; first is p1-workspace-scaffold. Contract adopted by Travis 2026-12-19 (decision contract-adoption-phase-1-rust-server-3449cfa1; scenarios PROTO-1, CHAT-1, ENG-1, LIB-1, LIB-2, LIB-3, SIDE-1, SIDE-2). VLBV: no build or run before B4. Task model assignments are in plan.md. Pins proposed in docs/decisions/0002; versions.toml is the owner's to edit. Independent review PENDING (external judge needs owner consent). _(recorded by an agent; progress, stage plan, 2026-12-19; via surreal-memory)_
- [lead] KBD analyze summary for phase phase-2a-chat-completions-parity: Seven candidates cover A–H. Evaluate llguidance 1.8.0 first, offline jsonschema, image and conditional pdfium-render while retaining the existing stack and building the protocol adapters. Isolated same-model review (JUDGE_MODEL_COLLISION) cleared the natural-stop ambiguity and worker isolation warning on revision, with native PDF eligibility, additive Attach error fields, pins, fixtures and adoption still open. _(recorded by an agent; progress, stage analyze, 2026-12-21; via surreal-memory)_
- [lead] KBD assess summary for phase phase-0-discovery: Fork GQAdonis/splash exists but is not vendored; engine-protocol.md and python-inventory.md exist from an unpinned source copy and are unexercised; baseline.md, verification.md, inprocess-feasibility.md, transcripts, license check and toolchain record are missing. Open: which machine is the target Mac, fork freshness vs upstream 1.8.2, model repo names. Adversarial review PENDING: judge exit 4 (JUDGE_MODEL_COLLISION, no distinct judge model configured). _(recorded by an agent; progress, stage assess, 2026-12-18; via surreal-memory)_
- [lead] KBD plan summary for phase phase-0-discovery: 7 changes, 22 tasks, ordered by dependency; first is p0-engine-build. Method for this phase is the signed KBD-METHOD deviation owner-reviewed-discovery (no adopted contract); the engine may be run during the phase. Task model assignments are in plan.md; independent review route unresolved (JUDGE_MODEL_COLLISION), plan review pending. Model downloads and Headscale access await Travis. _(recorded by an agent; progress, stage plan, 2026-12-18; via surreal-memory)_

## pk knowledge

- [pk:project] Karpathy session 48865f309e5d: Phase 1 is specified and planned, and it now waits on two things only you can do: adopt the contract and paste the dependency pins. No Rust is written yet. | 1 | `p1-workspace-scaffold` | 3 | | 2 | `p1-engine-protocol-codec` | 4 | | 3 | `p1-engine-supervisor` | 4 | _(recorded by an agent; lesson; via pk pk:karpathy-session-48865f309e5dd16f)_
- [pk:project] Karpathy session 03710052edbb: The contract is adopted and Execute is running: one task is done, two changes are being worked in the background, and the engine build is stopped on a decision from you. - **Contract adopted.** Decision `contract-adoption-phase-0-discovery-86e3c1d9`, digest `86e3c1d9…`; the readiness check now prints `READY` (exit 0) and the phase disposition is `OPEN`. - **Execute entered.** The stage is `in_progress` at KBD revision 40; `execution.md` and `execute-dispatch.json` are written. - **`p0-engine-build` task 1.1 complete.** `docs/decisions/0001-toolchain.md` records the machine, tool versions, the _(recorded by an agent; lesson; via pk pk:karpathy-session-03710052edbb81c7)_
- [pk:project] Karpathy session c865795df14d: Option B is re-recorded and in force, the engine builds on this Mac, and two of seven changes are complete. But upstream's own Metal kernel tests fail here on one test, which is the main thing for you to look at. | `p0-engine-build` | 3/3 | done | | `p0-python-inventory` | 3/3 | done | | `p0-model-files` | 2/3 | waiting on your download approval | _(recorded by an agent; lesson; via pk pk:karpathy-session-c865795df14d7e02)_

## Previous reflection

From `phase-1-rust-server/reflection.md`:

**Delta**

The plan expected one acceptance run. The first build passed but Clippy stopped execution before any scenario ran. Two lint repairs and one resource pause preceded the first eight passing results. The independent boundary review then found two reachable defects outside the eight scenarios. The final repair invalidated those results. Five cases ran on December 20 and three on December 21 on the same repaired candidate, a931b7a.

**Root Cause**

1. The codec and daemon contained lint violations. The adopted method reserved compiler feedback for the boundary. Another Cargo job prevented the LIB-1 launch until isolation returned.
2. Attach started its timer after response headers. Managed omitted preparation time. Separately, a permitted host list could exclude the IP in discovery. None of the eight oracles injected these conditions.
3. Incomplete historical metering left no support for certifying cumulative time, tool calls or no-progress cycles. All three authorized repairs were consumed.

**Corrective Actions**

1. Preserve raw failures and distinguish a pre-launch refusal from a failed scenario. Keep command receipts across authorized resumptions.
2. Commit 91d4302 enforced one deadline and bounded control calls. Commit a931b7a required the published IP. Independent source confirmation covered both repairs. The edge conditions remain unexercised at runtime.
3. Record cumulative usage from the first task in subsequent work. The signed [operator exit](amendments/phase-1-closure.json) acknowledges incomplete accounting. KBD recorded CLOSED_SUPERSEDED at revision 586 without withdrawals.

**Next Phase Seed**

Phase 2a · Chat Completions parity. Assess whether UAR agents and existing OpenAI Chat Completions clients can use RustySplash unchanged.

- Compare tool calls and streamed deltas, tool selection, parallel calls, strict tools and JSON schema responses against reference transcripts.
- Assess reasoning controls, image and PDF input, usage and timings, error shapes, ingress limits and unauthenticated loopback model discovery.
- Define the Section 8 UAR scripted tool task and a public library scenario. Keep Responses and Anthropic Messages in Phase 2b.

No Phase 1 scope was withdrawn. The signed successor authorizes assessment. Its behavior contract remains to be adopted.

## Knowledge gaps

*(none recorded)*
