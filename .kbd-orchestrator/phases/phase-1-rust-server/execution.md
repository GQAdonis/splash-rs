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

### p1-behaviour-scenarios 1.5 — signed harness amendment

- The operator wants one local application to stream a response from Rust, recover after an engine crash and cancel real work. A control that fails only because setup failed provides no evidence of any of these outcomes. The signed amendment requires a specific witnessed rejection and a clean shutdown.
- Task recall suggested a dated evidence folder and testing the actual entry point. Preserve the existing interrupted build and pin output. Use docs/discovery/evidence/2026-12-20-p1-boundary/b4-016f4a8f for the new attempt. The first three packet entries establish identity before the build. Keep each signed argv and exit in order.
- The registered owner change is p1-behaviour-scenarios. The seven production changes are complete. Task 1.4 is post-run evidence only. KBD reports legacy admission. The per-item dispatcher would move both final safety checks ahead of the scenarios and repeat shared commands under separate scopes. Use native integration gates scoped to the owner change to preserve the single ordered packet, including the final two safety checks. Keep raw gate output per command and record each observed scenario disposition in the KBD decision history and boundary-results.json. Do not close Phase 1 automatically.

The behavior-scenario design and task list now describe the signed controls. Source changes by file under features/ follow.

- src/fixtures.rs binds reference paths and defines the chat control. src/evidence.rs requires fresh evidence files in the command directory.
- tests/p1.rs counts selected scenarios and waits for cleanup. tests/steps/mod.rs loads receipt.rs, which correlates run, command, tag, assertion, step counts and failure cause before writing. tests/steps/world.rs carries typed observations and process identity.
- src/codec.rs and tests/steps/proto.rs distinguish a known byte flip from a decode failure.
- src/http.rs and tests/steps/server.rs observe one-token streaming and interrupted or uninterrupted service.
- src/bin/p1-host.rs and tests/steps/library.rs compare active requests and request counters before and after the stream ends on one PID. src/procs.rs distinguishes lsof's no-match status from an observation failure.
- tests/steps/sidecar.rs distinguishes local attachment from a successful standalone host and compares refused and successful connections.

LIB-2 uses the same finite 256-token ceiling in both arms so the retained stream can finish. This imposes no speed target. The verification engineer confirmed external calls against cucumber 08b5448 src/event.rs:696, src/writer/mod.rs:120–174, src/runner/basic.rs:503–505,2033–2076 and vendor/gherkin/src/lib.rs:410–451, Tokio 1.54.2 time/timeout.rs:86, serde_json 1.0.157 src/value/mod.rs:332,677,757 and futures StreamExt. No unresolved external symbol was reported. No generated execution during authoring.

### B4 stopped on lint

Travis separately approved one B4 packet with applications closed. KBD recorded the authorization at 13:23:25 UTC. Candidate 75cb7bc, binding 3. See boundary-results.json and docs/discovery/evidence/2026-12-20-p1-boundary/b4-016f4a8f for signed gate IDs, command arguments and output. Commands 1 through 3 matched both source revisions and both reference hashes. Command 4, cargo build --workspace --all-targets, exited 0. Cargo removed the stale rustysplashd → axum and splash-core → nix direct dependencies from Cargo.lock.

Command 5, cargo clippy --workspace --all-targets -- -D warnings, exited 101 at 13:25:55 UTC. The two reported errors were unnecessary_lazy_evaluations at request.rs:309 and chunks_exact_to_as_chunks at wire.rs:81 in splash-protocol. No commands 6–23 ran. No runtime verdict or baseline exists. No repair or rerun occurred. Legacy KBD recorded eight BLOCKED decisions at revisions 422–429 and approval wait p1-b4-lint at 430. No closure or successor authority.

### B5 attempt 1 — protocol lint

Travis authorized a single repair of both B4 lint diagnostics and resumption at command 5. KBD recorded KBD-B5-phase-1-rust-server-1-lint at revision 431 against the failed lint gate. This is a whole-packet prerequisite. KBD's per-item signature helper requires a previous FAIL on one scenario. None ran. Preserve the B4 authorization and all eight BLOCKED verdicts, with separate attempt records for this resumption. No scenario rerun is authorized.

The recalled Phase 0 exception is historical. Binding 3 still governs. The native engine integration engineer changed request.rs to use then_some on already available fields and wire.rs to iterate over checked four-byte arrays. The input slice length is exactly four times the count, checked before reading. Rust 1.100.1 core sources bool.rs:36, slice/mod.rs:1399, iter/traits/iterator.rs:3517 and num/uint_macros.rs:4138 confirmed the calls. Task 1.5 under p1-engine-protocol-codec reconciled at 30/31 tasks, with only the post-run baseline open.

Candidate 6b261d2 resumed at Clippy only. The command cargo clippy --workspace --all-targets -- -D warnings exited 101 on double_must_use at bins/rustysplashd/src/serve.rs:75–76. Neither earlier protocol diagnostic recurred. KBD gate 2fc8202e ended at 14:02:51 UTC. The first four commands were not repeated. No commands 6–23 ran. All eight scenarios remain BLOCKED. See boundary-results-b5-1.json and the dated b5-1-016f4a8f evidence directory. Original B4 results remain intact. One of three repair attempts used. Await owner authorization for further work.

### B5 attempt 2 — daemon lint

Travis authorized one repair and resumption at Clippy. KBD recorded KBD-B5-phase-1-rust-server-2-lint at revision 451 against the failed shared prerequisite. No behavior case has run. The native gateway engineer removed only the redundant must_use annotation from bins/rustysplashd/src/serve.rs. The exit-code mapping is unchanged. No new external calls. KBD and OpenSpec reconciled at 31/32 tasks. Following the recalled evidence guidance, retain the earlier attempts and their original paths and store this one separately.

Candidate 137012f resumed at command 5. Clippy exited 0. PROTO-1, CHAT-1 and ENG-1 each passed with one positive observation and one intended rejection after cleanup. The 128-token streaming request produced 44 chunks and one done marker. Engine recovery used a different PID and the follow-up returned HTTP 200. See boundary-results-b5-2.json and the corresponding dated command directories.

At command 12, KBD blocked scn-lib-1 before launch because other Cargo and rustc processes were active. It recorded no child exit. The original local gate output includes unrelated process arguments. Only its digest and redacted blocked.json are suitable for this public repository. No retry or additional source change. Two of three repairs used. The next unexecuted command is scn-lib-1. No baseline task completion or closure is claimed.

## 2026-12-20 · B5 attempt 2 resumed at LIB-1

The earlier block was pre-launch. KBD-RESUME-phase-1-rust-server-b5-2-lib-1 at revision 485 authorized commands 12–23 after resource contention cleared. The candidate retained all 111 recorded digests. Each remaining command ran once. No earlier success was repeated. The task recall on authorized execution applies to the recorded boundary only.

[Combined verdicts](boundary-results-b5-2-resumed.json) and [command evidence](../../../docs/discovery/evidence/2026-12-20-p1-boundary/b5-2-016f4a8f-resume-lib-1/) cover the continuation. The results files share digest dcf5739a35932e3ddee09b71de093ed5b82d210b7d8b7f32a06db1e23cff0401. The original B4 and both B5 records remain intact.

| Scenario | Verdict | Observation |
|---|---|---|
| PROTO-1 | PASS | 9 client frames and 22 events |
| CHAT-1 | PASS | HTTP 200, 44 content chunks, 128 tokens, one done marker |
| ENG-1 | PASS | Replacement PID and successful follow-up |
| LIB-1 | PASS | 64 tokens with no host or engine listener |
| LIB-2 | PASS | Same PID, one cancellation, idle in 254 ms |
| LIB-3 | PASS | Both processes gone by 30 seconds |
| SIDE-1 | PASS | Attached with one engine |
| SIDE-2 | PASS | Ready sidecar refused the non-loopback connection |

Each positive case exited 0. Each control exited 101 on its intended assertion with zero cleanup failures. Both repository checks exited 0 with empty output. KBD recorded the five remaining verdicts at revisions 511–515. The lead copied the existing CHAT-1 measurement into the baseline after the verification engineer confirmed its meaning. No additional measurement. Task 1.4 completed at change 8 of 8. Reconciliation returned clean with 32/32 in all three views. Two progress memory records queued after pk exited 1.

### Review and signature hold

[Independent findings](../../../.agent-team/rustysplash-core/reviews/2026-12-20-phase-1-boundary.md) cover the missing end-to-end deadline and the Host configuration mismatch. Revision 521 records the unresolved phase-1-boundary-review blocker. No new repair, execution, closure or successor was authorized. Two repairs of three consumed. The derived method context still reads the original adopted-contract.json. Binding 3 and its frozen snapshot 016f4a8f govern.

The unsigned amendments/phase-1-closure.json passed read-only KBD phase validate-exit. It proposes CLOSED_SUPERSEDED with eight PASS entries and zero withdrawals because cumulative budget accounting is incomplete. Ordinary PASS closure cannot establish those limits. The owner has not accepted that proposal. The unsigned amendments/start-phase-2a.json uses the projected closure key for those exact exit bytes and the proposed phase-2a-chat-completions-parity identifier. Confirm the key against the canonical closure before using the successor. Any evidence or decision change requires fresh drafts. Hold both signatures pending review disposition.

## B5 attempt 3 · final repair

Travis authorized both findings in KBD-B5-phase-1-rust-server-3-review at revision 522. Revision 523 cleared only the approval wait. Native rust_architect implemented p1-core-library/1.5. The recalled early plan count is historical. Binding 3 and the registered review tasks govern. One absolute deadline now covers setup and streaming in both modes, including a blocked queue. Managed gives the engine only the remaining duration. An in-flight blocking tokenizer may finish after expiry but its result is discarded. Readiness and status apply the existing five seconds through the full exchange. New calls confirmed against Tokio 1.54.2, Reqwest 0.13.5 and tracing 0.1.45. No execution yet.

Source changes invalidate prior verdicts. Do not sign the earlier phase-1-closure.json or start-phase-2a.json. The former covers the previous candidate and the latter is bound to its proposed key.

Native api_gateway_engineer implemented p1-server-and-cli/1.5. The resolved daemon host list must include 127.0.0.1. Earlier recall about Phase 0 does not change configuration precedence, the default host list, or Origin rejection. No unconfirmed external calls. Independent read-only confirmation of the combined diff found both findings resolved. KBD, projection and backend agree on 34/34 tasks and the binding 3 readiness checker returned READY.

The five directly affected cases are CHAT-1 and ENG-1 for daemon chat, LIB-1 and LIB-2 for managed generation and cancellation, and SIDE-1 for Attach. The harness starts target/debug/rustysplashd as a separate binary so it must be rebuilt for this candidate. No change to codec, managed host termination or socket binding. All prior receipts are historical under binding 3. A partial run cannot claim full Phase 1 acceptance.

### Attempt 3 outcome · 2026-12-20

The owner confirmed five affected scenarios and their controls once, leaving the other three stale. Candidate a931b7a changed only four splash-core source files and daemon config.rs among the 111 tracked inputs. The engine identities matched. The fresh daemon prerequisite `cargo build -p rustysplashd --bin rustysplashd` exited 0. The scenario commands used `cargo test -p splash-features --test p1 -- --tags @ID` with the respective signed environment switch for each control. Exact argument lists and gate receipts are in [the attempt ledger](boundary-results-b5-3.json) and [command directories](../../../docs/discovery/evidence/2026-12-20-p1-boundary/b5-3-016f4a8f/).

| Case | Result | Control observation |
|---|---|---|
| CHAT-1 | PASS · 43 chunks, 128 tokens, HTTP 200 | One token and one chunk |
| ENG-1 | PASS · engine_recovering, replacement PID, HTTP 200 | Uninterrupted completion on original PID |
| LIB-1 | PASS · 64 tokens without listeners | One host listener |
| LIB-2 | PASS · idle after 253 ms, one cancellation | One completion, no cancellation |
| SIDE-1 | PASS · attached to one engine | Managed with no sidecar |

All five positive commands exited 0. Each negative control exited 101 on exactly the adopted assertion with no cleanup failures. No repeat. No standalone lint or workspace checks. KBD recorded outcomes at 560–567. PROTO-1, LIB-3 and SIDE-2 are NOT_EXERCISED on this candidate. The signed cases do not inject a slow consumer, a stalled response or an invalid host list. The source review confirmed both fixes. It cannot establish those edge cases at runtime.

Phase 1 remains open at revision 568 with phase-1-stale-scenarios unresolved and 3/3 repairs consumed. This supersedes the earlier review hold. The original baseline remains a measurement of 137012f. The previous unsigned closure and successor drafts are stale. No transition or further execution.

## 2026-12-21 · Phase 1 evidence refresh

The owner authorized only the three stale scenarios and their controls, once each. KBD recorded KBD-REFRESH-phase-1-rust-server-b5-3-016f4a8f at revision 569. No fourth repair. All 111 recorded inputs matched a931b7a before and after this refresh. Both engine commits and the reference executable and Metal library matched binding 3. The five PASS receipts from 2026-12-20 remain unchanged.

The integration gates ran `cargo test -p splash-features --test p1 -- --tags @ID` with the indicated tag, followed by the same scenario with its signed control switch. The [combined results](boundary-results-b5-3-refreshed.json) include the exact command arguments and the [dated evidence](../../../docs/discovery/evidence/2026-12-21-p1-boundary/b5-3-016f4a8f-refresh/) holds the six receipts and command output. All positives exited 0. Each control exited 101 at its sole expected assertion. Cleanup failures were zero.

| Scenario | PASS observation | Control |
|---|---|---|
| PROTO-1 | 9 frames matched, 22 events decoded | Byte 16 flipped in all nine frames |
| LIB-3 | Host and engine gone by 30 seconds | Both retained through the deadline |
| SIDE-2 | Non-loopback refused on port 59266 | Loopback connected on port 59572 |

Revisions 582–584 recorded the verdicts. Revision 585 cleared phase-1-stale-scenarios. The historical method index still compares the old adopted-contract.json with the current binding. The readiness checker returned READY for signed binding 3, digest 016f4a8f. The combined results have SHA-256 36ebddfdcc5e790ed5d975ac41f6a63b2f97d8ea970823adea0f2b54e3c84f84.

The new [closure draft](amendments/phase-1-closure.json) and [start draft](amendments/start-phase-2a.json) supersede the earlier unsigned drafts. Read-only phase validate-exit returned valid true. The proposed operator exit records CLOSED_SUPERSEDED, all eight PASS and no withdrawals. Three repairs were used. Historical time, tool calls and no-progress cycles remain incomplete. The projected predecessor key is 8083944689ada3c504e4f304f751ab200b6f776a14f6ea1f6050119c44d1746c. Compare it to the canonical closure before using the successor. No signatures or transitions.
