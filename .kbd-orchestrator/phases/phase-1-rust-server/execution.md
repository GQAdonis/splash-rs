EXECUTION: phase-1-rust-server
Project: splash-rs (RustySplash)
Date: 2026-12-19
Selected backend: openspec
Dispatched to: SELF (Claude Code lead session), with role subagents for independent crates
Backend rationale: OpenSpec is pinned in project.json; all eight changes exist as OpenSpec changes with spec deltas.
Backend entrypoint: /kbd-apply, one task at a time (begin-task / end-task).
Source plan: .kbd-orchestrator/phases/phase-1-rust-server/plan.md
Contract: .kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json, digest 3449cfa16b3c6ad0245ccbe60dbb69837f6ef5aedf94a9d6ac11c6360f77de01, decision contract-adoption-phase-1-rust-server-3449cfa1, adopted on Travis's instruction ("Proceed as described for the Phase 1 contract", 2026-12-19)
Method: VLBV. No cargo build, check, test, clippy, fmt-check or run of generated code before the B4 packet. Reading source and documentation is allowed.

EXECUTION SCOPE

- p1-workspace-scaffold: Scaffold the Cargo workspace (3 tasks, role rust-architect)
- p1-engine-protocol-codec: Encode and decode the engine frame protocol (4 tasks, role engine-integration-engineer)
- p1-engine-supervisor: Supervise the engine as a child process (4 tasks, role engine-integration-engineer)
- p1-chat-minimal: Prepare prompts and decode output in Rust (4 tasks, role api-gateway-engineer)
- p1-core-library: Compose the public splash-core API (4 tasks, role rust-architect)
- p1-http-api: Serve chat completions over HTTP (3 tasks, role api-gateway-engineer)
- p1-server-and-cli: Build the server and CLI binaries (3 tasks, role api-gateway-engineer)
- p1-behaviour-scenarios: Write the Phase 1 behaviour scenarios and take the first baseline (4 tasks, role verification-engineer)

DISPATCH

Every task: plan.md "Task model assignments", row phase-1-rust-server | <change> | <task>. Model Anthropic claude-fable-5-2, native route, available (this session runs on it). Order: scaffold; then codec and chat layer (independent of each other); supervisor; core; API; binaries; scenarios last.

LESSONS APPLIED

- Only behaviour shown through the Rust service counts: no step runs upstream's server.
- The boundary run needs other applications closed; memory state is recorded with it.
- Review route unresolved: reviews stay pending until the owner allows the external judge.

BLOCKERS

- B1 pins: versions.toml is the owner's file. The workspace declares the versions proposed in docs/decisions/0002-phase-1-dependencies.md.
- B2 independent review route: unresolved.

EXECUTION LOG
- 2026-12-19: contract amended by signed manifest amendments/amend-contract-40f81d48.json (decision contract-adoption-phase-1-rust-server-40f81d48, digest 40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e): vocabulary requirement in p1-chat-minimal corrected to the source rule. No scenario changed. Readiness READY (exit 0).
- 2026-12-19: p1-workspace-scaffold 3/3, p1-engine-protocol-codec 4/4, p1-chat-minimal 4/4 written; p1-engine-supervisor dispatched. Nothing built or run.
- 2026-12-19: all seven production changes written (25 tasks) and scenarios authored (p1-behaviour-scenarios 3/4; 1.4 waits for the boundary run). Nothing built or run. Boundary run needs the owner: approval, other applications closed, pins in versions.toml.

2026-12-20 — Codex handoff at a9f24a6, revision 310

- Supersedes the B1 pin blocker above. versions.toml holds the owner’s 22 pins. B2 has a local source review recorded in .agent-team/rustysplash-core/reviews/2026-12-20-phase-1-pre-boundary-review.md. External review remains unauthorized.
- The signed binding is revision 2 (40f81d48). The original contract and handoff snapshots are historical. All three task counts agree at 28/29. Task 1.4 waits for B4. The two interrupted dependency builds supply no scenario verdict. Retain unknown consumption and existing evidence.
- Travis directed p1-review-remediation before B4. A source review found seven high risks and three acceptance defects. Preserve the single parent boundary and require signed changes to the parent contract.

## 2026-12-20 — Return from review remediation

- Signed KBD-EXIT-p1-review-remediation-return-to-parent recorded CLOSED_UNMET at revision 401. The child handed all eight outcomes back without running them. Its reflection documents an auxiliary finalizer incompatibility with the registered nested ID. The parent resumed at revision 403.
- Binding 3 (016f4a8f) supersedes binding 2. Its path is review-amendment-candidate.json. The runtime accepted the signed S1–S3 manifest and both signature blockers were cleared by revision 406. The advisory method generator reads the original adopted-contract.json and reports a mismatch. The package readiness check with --contract and the bound path returned READY and the current digest. The signed owner amendment and canonical phase disposition govern.
- The owner separately approved one Phase 1 B4 run with other applications closed. Previous interrupted dependency builds have no workspace or scenario verdict. Preserve their pin.txt and build.txt. Prior tool and time usage are incompletely metered. No fresh budget is assumed.
