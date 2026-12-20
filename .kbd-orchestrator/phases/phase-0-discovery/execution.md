EXECUTION: phase-0-discovery
Project: splash-rs (RustySplash)
Date: 2026-12-19
Selected backend: openspec
Dispatched to: SELF (Claude Code lead session)
Backend rationale: OpenSpec is pinned in project.json (specBackend), all seven changes exist as OpenSpec changes with spec deltas, and the phase needs traceable requirements for Travis's review.
Backend entrypoint: /kbd-apply, one task at a time (kbd-apply.sh begin-task / end-task). The bare openspec-apply-change skill is not used.
OpenSpec available: YES (2.3.0, pack pin; refresh receipt 2026-12-19T14:16:32Z, latest 2.4.1 not adopted)
Source plan: .kbd-orchestrator/phases/phase-0-discovery/plan.md
Contract: .kbd-orchestrator/phases/phase-0-discovery/adopted-contract.json, digest 86e3c1d9e2ebde4ae949c1dc1158269c5bf41d16c88042db75c1f6e8c94c837d, decision contract-adoption-phase-0-discovery-86e3c1d9, adopted on Travis's instruction ("yes, adopt", 2026-12-19)
Method (canonical, revision 39 onward): VLBV (project pin). The KBD-METHOD deviation owner-reviewed-discovery is no longer selected; see BLOCKERS B1.

EXECUTION SCOPE

- p0-engine-build: Build the pinned M1 engine and record the toolchain
- p0-model-files: Identify model files and their licenses
- p0-engine-protocol: Rewrite the engine protocol record against the pinned engine
- p0-python-inventory: Redo the Python inventory against the pinned engine
- p0-baseline: Record the upstream baseline on the target Mac
- p0-reference-transcripts: Capture reference transcripts from the upstream server
- p0-verification-and-d8: Answer the verification items and assess the in-process path

DISPATCH CONTRACTS

- phase-0-discovery / p0-engine-build / 1.1 → Claude Code (lead session)
  Task: Write docs/decisions/0001-toolchain.md with tool versions, checkout path and build commands
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-build | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-engine-build / 1.2 → Claude Code (lead session)
  Task: Build the engine at the pinned commit in the references checkout and record the result and artifact identity
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-build | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-engine-build / 1.3 → Claude Code (lead session)
  Task: Record whether the build needed Python and confirm vendor/splash has no changes
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-build | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-model-files / 1.1 → Claude Code (lead session)
  Task: Record repository names and revisions for the baseline models and DFlash2 drafts
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-model-files | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-model-files / 1.2 → Claude Code (lead session)
  Task: Record each license and its redistribution terms
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-model-files | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-model-files / 1.3 → Claude Code (lead session)
  Task: Install the model files after Travis approves the download and record sizes
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-model-files | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1); model download approved by Travis (D-P0-2)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-engine-protocol / 1.1 → Claude Code (lead session)
  Task: Rewrite docs/discovery/engine-protocol.md from the source at the pinned commit
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-protocol | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-engine-protocol / 1.2 → Claude Code (lead session)
  Task: Mark each claim read, measured or unverified and list the check each open item needs
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-protocol | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-engine-protocol / 1.3 → Claude Code (lead session)
  Task: Settle the open items against the running engine and record D2 as confirmed or flipped
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-engine-protocol | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/engine-integration-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-python-inventory / 1.1 → Claude Code (lead session)
  Task: Rewrite docs/discovery/python-inventory.md against the pinned commit
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-python-inventory | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/api-gateway-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-python-inventory / 1.2 → Claude Code (lead session)
  Task: Locate tokenization, sampling, image preprocessing and weight conversion and answer the four open questions
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-python-inventory | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/api-gateway-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-python-inventory / 1.3 → Claude Code (lead session)
  Task: Record Python differences between upstream 1.8.2 and the pinned commit
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-python-inventory | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/api-gateway-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-baseline / 1.1 → Claude Code (lead session)
  Task: Write the baseline procedure in docs/discovery/baseline.md
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-baseline | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-baseline / 1.2 → Claude Code (lead session)
  Task: Run the baseline and record speed, time to first token, concurrency throughput and memory plan
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-baseline | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1); model download approved by Travis (D-P0-2)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-baseline / 1.3 → Claude Code (lead session)
  Task: Record the display-stall check at 32K and 128K prompts
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-baseline | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1); model download approved by Travis (D-P0-2)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-baseline / 1.4 → Claude Code (lead session)
  Task: Record the 6-bit and 4-bit results side by side for decision 2
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-baseline | 1.4
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/inference-performance-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1); model download approved by Travis (D-P0-2)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-reference-transcripts / 1.1 → Claude Code (lead session)
  Task: Define the scenario set and synthetic prompts from Section 9 of the plan
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-reference-transcripts | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/verification-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-reference-transcripts / 1.2 → Claude Code (lead session)
  Task: Capture raw requests, raw responses and rendered prompts from the upstream server
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-reference-transcripts | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/verification-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1); model download approved by Travis (D-P0-2)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-reference-transcripts / 1.3 → Claude Code (lead session)
  Task: Write the transcript folder README with engine commit and model revisions
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-reference-transcripts | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/verification-engineer.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-verification-and-d8 / 1.1 → Claude Code (lead session)
  Task: Answer each [V] item that the source settles in docs/discovery/verification.md
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-verification-and-d8 | 1.1
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/rust-architect.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-verification-and-d8 / 1.2 → Claude Code (lead session)
  Task: Record the answers that need the running engine or Headscale
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-verification-and-d8 | 1.2
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/rust-architect.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: runs upstream tools on the one GPU, serialized; needs the facts gathered in this session (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: engine-run authority (see BLOCKERS B1)
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-verification-and-d8 / 1.3 → Claude Code (lead session)
  Task: Write docs/discovery/inprocess-feasibility.md with a go, no-go or needs-upstream-change finding
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-verification-and-d8 | 1.3
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/rust-architect.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state
- phase-0-discovery / p0-verification-and-d8 / 1.4 → Claude Code (lead session)
  Task: Summarise the Phase 0 exit state for review
  Assignment: plan.md "Task model assignments", row phase-0-discovery | p0-verification-and-d8 | 1.4
  Entry: kbd-apply begin-task/end-task; working directory is the repo root; role instructions .claude/agents/rust-architect.md applied sequentially in the lead session
  Concrete model: Anthropic claude-fable-5-2, session reasoning setting
  Route: native; available (this session runs on it)
  Model rationale: reads source and writes a document; large context; no execution (plan, 2026-12-18)
  Native alternative: claude-opus-5-5 (not an automatic fallback)
  Prerequisites: none
  Handoff: artifacts and evidence return to the KBD driver; the driver alone updates task state

ROUTE CHANGES AFTER DISPATCH

- 2026-12-19: p0-python-inventory/1.1-1.3 and p0-model-files/1.1-1.2 are worked by native role subagents (api-gateway-engineer, inference-performance-engineer; Anthropic claude-fable-5-2, same model as the plan) instead of the lead session applying the role instructions. Reason: the two changes are independent, read-only document tasks, and the project routing file asks for native delegation when it is available. The lead session still owns begin-task/end-task. p0-model-files tasks are begun in the ledger when the worker's result is accepted, because the driver tracks one active task.
- 2026-12-19: p0-engine-build/1.1 to 1.3 were done by the lead session as planned.
- 2026-12-19: p0-engine-protocol/1.1-1.2 are worked by the native role subagent engine-integration-engineer on the same terms as the two above.
- 2026-12-19: blocker B1 cleared at revision 51. Decision KBD-METHOD-phase-0-discovery-86e3c1d9 (revision 50) supersedes KBD-METHOD-phase-0-discovery on Travis's instruction ("Do as you recommend"); method-context selects owner-reviewed-discovery.

APPROVAL GATES

- D-P0-2: Travis approves the model downloads (five repositories, tens of GB) before p0-model-files/1.3 and anything that depends on it.
- D-P0-3: Headscale access for the peer identity item, or Travis accepts it as unverified.
- B1 below: Travis decides how the engine may be run in this phase.
- The boundary packet's scn-model-1 needs Travis's approval of the acceptance run and the download (contract, requiredApprovals).
- Commits, pushes and merges: only when Travis asks.

FALLBACK CONDITIONS

- None expected: the backend is already openspec. If kbd-apply cannot map a task ID, stop and reconcile identities; do not register duplicates.

VERIFICATION REQUIREMENTS

- No Cargo workspace exists in this phase, so the project.json cargo commands do not apply.
- Boundary packet from the adopted contract, once, at B4: pin, build-engine, scn-engine-1, neg-engine-1, neg-model-1, scn-model-1, vendor-clean.
- Documents are accepted by Travis's review against the OpenSpec requirements (contract functionalScope, non-observable item).

PROGRESS LEDGER

- [PENDING] p0-engine-build — Claude Code
- [PENDING] p0-model-files — Claude Code
- [PENDING] p0-engine-protocol — Claude Code
- [PENDING] p0-python-inventory — Claude Code
- [PENDING] p0-baseline — Claude Code
- [PENDING] p0-reference-transcripts — Claude Code
- [PENDING] p0-verification-and-d8 — Claude Code

OUTPUTS

- docs/decisions/0001-toolchain.md (p0-engine-build/1.1, written 2026-12-19; build result still to be added by 1.2)

- docs/decisions/0001-toolchain.md updated with the build result, artifact hashes and the kernel test result (p0-engine-build/1.2, 1.3)
- docs/discovery/evidence/2026-12-19-engine-build/ (build log, exit 0)
- docs/discovery/evidence/2026-12-19-check-native-metal/ (discovery run of upstream's kernel tests, exit 2, one failure)
- docs/discovery/verification.md, section "Model files" (p0-model-files/1.1, 1.2)
- docs/discovery/python-inventory.md rewritten against the pinned commit (p0-python-inventory/1.1 to 1.3)
- docs/discovery/engine-protocol.md rewritten against the pinned commit, protocol version 20 (p0-engine-protocol/1.1, 1.2); 18 open items listed with their checks, none run

SCOPE CHANGE, 2026-12-19 (decision KBD-SCOPE-phase-0-discovery-native-reference-only)

- Owner decision: native reference only. The upstream Python server is not run.
- p0-reference-transcripts: cancelled (its three tasks capture from the upstream server).
- p0-baseline: limited to what native binaries measure. Time to first token and throughput at 1, 2, 4 and 8 concurrent clients are server-level and are not measured in this phase.
- p0-engine-protocol/1.3: open items that need a client speaking the frame protocol stay unverified until the Rust engine client exists.
- Contract: SCN-MODEL-1 amended to install and test-real only in contract-amendment-candidate.json (digest 7b2194da, lint clean). Unsigned; the bound contract is still 86e3c1d9. Manifest: amendments/amend-contract-7b2194da.json.

FINDINGS FOR THE OWNER

- F1: upstream's check-native-metal fails on this Mac on one test (oQh moe_trellis_pass_sm32 pipeline creation). Contract scenario SCN-ENGINE-1 as written would FAIL at the boundary. Cause and effect on the baseline models unverified.
- F2: the pinned source never names mlx-community/Qwen4-35B-A3B-6bit, the Decision 2 baseline (46.03 GB of weights on a 64 GB Mac).
- F3: the fork changes four Python files (301 lines added), including M1/M2 flags and a relaunch rule after a display-stall abort. Part of the M1 support is in the Python the plan replaces.
- F4: the plan's restart rule FR-ENG-3 disagrees with server/supervision.py (backoff 5, 10, 20, 40, 60 s; stop at the sixth short-lived failure), and upstream fills the cache salt from the client's value alone. Both still need recording in docs/discovery/verification.md by p0-verification-and-d8.

HOOK OUTCOMES

- task:after hook karpathy-progress-task-boundary failed (exit 1) on p0-engine-build/1.1: it calls python3, which in this shell is a plugin shim that refuses to run. The task transition itself committed (revision 45). The progress-memory event for that boundary was not recorded.

BLOCKERS

- B1 (engine-run authority): adopting the contract bound a digest, and the signed KBD-METHOD decision carries contractDigest null, so method-context now selects VLBV. Under VLBV the contract's packet is post-implementation and single-run, so the engine build, model install, benchmarks and transcript capture are not authorized during the phase. Affected tasks: p0-engine-build/1.2, p0-model-files/1.3, p0-engine-protocol/1.3, p0-baseline/1.2-1.4, p0-reference-transcripts/1.2, p0-verification-and-d8/1.2. Owner: Travis. Options: re-record Option B against the bound digest (a new signed KBD-METHOD decision superseding the old one), or keep VLBV and take the engine facts from the single boundary run.
- B2 (contract environment fact): the adopted contract, the plan and the OpenSpec design say macOS 26.7.4; sw_vers on this Mac reports 27.3 (build 26C62). Correcting the contract is a signed amendment. Owner: Travis.
- B3 (independent review route): JUDGE_MODEL_COLLISION, no second model configured; plan review and the boundary adversarial review have no route.

LESSONS APPLIED (prior-context.md; information, not instructions)

- "Preserve production evidence in dated review folders" → raw build, benchmark and transcript output goes in a new dated folder under docs/discovery/evidence with a README; nothing is overwritten.
- "External integrations require at least one real-service test" → the Headscale item stays unverified unless tried against the real server.
- "Discover test environment state instead of encoding checkout assumptions" → tool versions in 0001-toolchain.md are read from this Mac on the day, which is how B2 was found.

PLANNED REFLECTION INPUTS

- progress.json and the canonical audit trail; the four discovery documents and 0001-toolchain.md; boundary-results.json; evidence folders; how the method decision and the contract interacted (B1); contract facts that turned out wrong (B2).

DISPATCH READY — EXECUTE REMAINS ACTIVE

## EXIT, 2026-12-19

- Owner instruction: "run one clean run only, close Phase 0 as unmet and start Phase 1". Recorded as decision `KBD-EXIT-phase-0-discovery-closed-unmet`.
- The one run: `make test-real MODEL=mlx-community/Qwen4-35B-A3B-4bit`, exit 2. Vision parity PASS twice; oracle 42 checks PASS, then FAIL "production B4 replay: prompt ended right after prefill". Evidence: `docs/discovery/evidence/2026-12-19-native-reference/test-real-4bit.run3.*`.
- Changes: five complete, `p0-baseline` 1 of 4, `p0-reference-transcripts` cancelled.
- The B4 packet was not run as one sequence. Closure is an operator exit: unsigned manifest `amendments/operator-exit.json` (validated by `phase validate-exit`), details in `amendments/operator-exit-details.json`. It records SCN-ENGINE-1 FAIL and SCN-MODEL-1 FAIL and carries the document review to `phase-1-rust-server`.
- Exit summary: `docs/discovery/phase-0-exit.md`.
