# Phase 1 review remediation

Parent B4 only. All results here are source observations. No compilation or runtime claims.

## p1r-ownership · 1.1

H1/H2/H7/M13 confirmed. builder.rs and lib.rs expose EngineReservation. discovery.rs and home.rs lock the stable file and publish a separately locked record atomically. managed.rs and splash.rs retain ownership through publication and cleanup. Core Cargo.toml drops nix. engine.rs retains the guard in the supervisor task, launch.rs reaps on cancellation, supervisor.rs threads cancellation. serve.rs reserves before bind. Both design notes reflect L4. Pinned Rust fs.rs, Tokio 1.54.2 and serde_json 1.0.157 confirm new calls. Stale record after abrupt exit is harmless only if lock semantics hold at runtime.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplashd/src/serve.rs
- crates/splash-core/Cargo.toml
- crates/splash-core/src/builder.rs
- crates/splash-core/src/discovery.rs
- crates/splash-core/src/home.rs
- crates/splash-core/src/lib.rs
- crates/splash-core/src/managed.rs
- crates/splash-core/src/splash.rs
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/launch.rs
- crates/splash-engine/src/supervisor.rs
- openspec/changes/p1-core-library/design.md
- openspec/changes/p1-server-and-cli/design.md

## p1r-serve · 1.1

H3 confirmed. splash-api/src/lib.rs now serves the listener with graceful shutdown. Its manifest enables Tokio net. rustysplashd/src/serve.rs delegates to it and the daemon manifest drops Axum. Updated HTTP design. Source lookup of axum.workspace and axum::serve returned only splash-api. Pinned Axum 0.8.9 serve/mod.rs and Tokio 1.54.2 task/spawn.rs confirm the calls.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplashd/Cargo.toml
- bins/rustysplashd/src/serve.rs
- crates/splash-api/Cargo.toml
- crates/splash-api/src/lib.rs
- openspec/changes/p1-http-api/design.md

## p1r-loopback · 1.1

H4 confirmed at the unauthenticated loopback boundary. New authority.rs rejects Origin and missing, conflicting, malformed or nonlocal authority before handlers. API lib.rs and state.rs apply it to all paths. Daemon config.rs and serve.rs expose a narrowing allowlist. Removing 127.0.0.1 also denies Attach and CLI status via the published address. Both designs record the rule. Pinned axum middleware/from_fn.rs, http header/map.rs and clap_builder arg.rs confirm these interfaces.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplashd/src/config.rs
- bins/rustysplashd/src/serve.rs
- crates/splash-api/src/authority.rs
- crates/splash-api/src/lib.rs
- crates/splash-api/src/state.rs
- openspec/changes/p1-http-api/design.md
- openspec/changes/p1-server-and-cli/design.md

## p1r-admission · 1.1

H5 confirmed in serving.rs. Engine config sets a nonzero 64 default. Supervisor supplies it on each launch. Engine and error expose typed Busy. Core builder, lib and managed pass the cap. Core error, generate, attach and sse preserve EngineBusy and Retry-After. Daemon config and serve accept the limit by file, environment and flag. API error returns HTTP 503 frontend_overloaded on full admission per owner decision. The existing 409 release conflict is separate. Four designs and docs/discovery/verification.md record this distinction. Source evidence in vendor/splash/server/runtime.py:869 and backend.py:1845, http 1.6.0 header and reqwest 0.13.5 response.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplashd/src/config.rs
- bins/rustysplashd/src/serve.rs
- crates/splash-api/src/error.rs
- crates/splash-core/src/attach.rs
- crates/splash-core/src/builder.rs
- crates/splash-core/src/error.rs
- crates/splash-core/src/generate.rs
- crates/splash-core/src/lib.rs
- crates/splash-core/src/managed.rs
- crates/splash-core/src/sse.rs
- crates/splash-engine/src/config.rs
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/error.rs
- crates/splash-engine/src/serving.rs
- crates/splash-engine/src/supervisor.rs
- openspec/changes/p1-core-library/design.md
- openspec/changes/p1-engine-supervisor/design.md
- openspec/changes/p1-http-api/design.md
- openspec/changes/p1-server-and-cli/design.md

## p1r-stop · 1.1

H6 confirmed. supervisor.rs publishes Stopped or Failed, closes and drains the inbox including outstanding permits and refuses work before bounded cleanup. engine.rs waits for completion through watch closure. Updated the supervisor design. Tokio 1.54.2 sync/mpsc/bounded.rs:438–478 and sync/watch.rs:795–836 confirm the operations. Recovery cancellation follows under M5.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/supervisor.rs
- openspec/changes/p1-engine-supervisor/design.md

## p1r-compatibility · 1.1

Added ChatTemplate Send + Sync invariant in template.rs. dependency-evidence.md records registry, toolchain and fork source references, including the explicit limits of HTTP EOF detection and Clippy source inspection. No unresolved external call reported by the roles at F. No speculative keep-alive or lint suppression.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- crates/splash-chat/src/template.rs

## p1r-lifecycle · 1.1

M1–M8, M10 and M12 confirmed by source. M13 shares A’s lock fix. API error/request and core attach/sse preserve parameters, context counts, engine codes and retry hints. Core types and status are extensible. Protocol event, engine errors, serving and launch restrict engine message text to the requester. API log/stream carry the request ID. Chat request, prepare, lib and error remove duplicate refusal policy. Core stream owns pump tasks. New engine shutdown.rs tracks escalation and supervisor joins, process owns pipes and supervisor keeps the lock through reaping. Core builder and managed expose shutdown during launch. Daemon config, logging, serve and example YAML show layered settings, printable redacted JSON and one 15-second total deadline with a 5-second drain. A second signal forces cleanup. The last tenth (up to 1s) is reserved for forced cleanup. A missed deadline reports failure. CLI handles extensible mode. Harness procs, host, server, world and p1 report forced cleanup, including a 17-second grace for the daemon. Six design files reflect behavior. No acceptance control was changed. OS delays after kill can outlast the caller.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplash/src/main.rs
- bins/rustysplashd/rustysplashd.example.yaml
- bins/rustysplashd/src/config.rs
- bins/rustysplashd/src/logging.rs
- bins/rustysplashd/src/serve.rs
- crates/splash-api/src/error.rs
- crates/splash-api/src/log.rs
- crates/splash-api/src/request.rs
- crates/splash-api/src/state.rs
- crates/splash-api/src/stream.rs
- crates/splash-chat/src/error.rs
- crates/splash-chat/src/lib.rs
- crates/splash-chat/src/prepare.rs
- crates/splash-chat/src/request.rs
- crates/splash-core/src/attach.rs
- crates/splash-core/src/builder.rs
- crates/splash-core/src/error.rs
- crates/splash-core/src/generate.rs
- crates/splash-core/src/lib.rs
- crates/splash-core/src/managed.rs
- crates/splash-core/src/splash.rs
- crates/splash-core/src/sse.rs
- crates/splash-core/src/status.rs
- crates/splash-core/src/stream.rs
- crates/splash-core/src/types.rs
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/error.rs
- crates/splash-engine/src/launch.rs
- crates/splash-engine/src/lib.rs
- crates/splash-engine/src/process.rs
- crates/splash-engine/src/serving.rs
- crates/splash-engine/src/shutdown.rs
- crates/splash-engine/src/supervisor.rs
- crates/splash-protocol/src/event.rs
- features/src/host.rs
- features/src/procs.rs
- features/src/server.rs
- features/tests/p1.rs
- features/tests/steps/world.rs
- openspec/changes/p1-behaviour-scenarios/design.md
- openspec/changes/p1-chat-minimal/design.md
- openspec/changes/p1-core-library/design.md
- openspec/changes/p1-engine-supervisor/design.md
- openspec/changes/p1-http-api/design.md
- openspec/changes/p1-server-and-cli/design.md

## p1r-diagnostics · 1.1

L1, L3–6, L8, L13 and L14. Core status handles unknown variants. Core builder, home, locate and lib expose one resolve_home helper and leave configuration to callers. Managed status and engine clock, state, supervisor and handle use current retry hints. Subscriptions mark the initial state seen. Protocol status Debug omits nested JSON. Cargo.toml drops unused workspace entries only. Daemon config, logging, lib, serve and both main files validate log filters, handle SIGHUP and implement stderr and exit codes. Status shares home selection and supports --print-config without loading a model. Example YAML and designs explain the behavior. A bare tracing target is valid syntax. No new CLI settings for the sidecar launch mode. Source references are in dependency-evidence.md.

The recall described older Phase 1 work. The signed binding still governs. No unrequested functionality. Build, lint and behavior remain unverified until owner-approved B4. Source inventory follows.
- bins/rustysplash/src/main.rs
- bins/rustysplashd/rustysplashd.example.yaml
- bins/rustysplashd/src/config.rs
- bins/rustysplashd/src/lib.rs
- bins/rustysplashd/src/logging.rs
- bins/rustysplashd/src/main.rs
- bins/rustysplashd/src/serve.rs
- Cargo.toml
- crates/splash-core/src/builder.rs
- crates/splash-core/src/home.rs
- crates/splash-core/src/lib.rs
- crates/splash-core/src/locate.rs
- crates/splash-core/src/managed.rs
- crates/splash-core/src/status.rs
- crates/splash-engine/src/clock.rs
- crates/splash-engine/src/engine.rs
- crates/splash-engine/src/state.rs
- crates/splash-engine/src/supervisor.rs
- crates/splash-protocol/src/status.rs
- openspec/changes/p1-core-library/design.md
- openspec/changes/p1-engine-protocol-codec/design.md
- openspec/changes/p1-engine-supervisor/design.md
- openspec/changes/p1-server-and-cli/design.md
- openspec/changes/p1-workspace-scaffold/design.md

## p1r-lifecycle · 1.2

The single independent review of a9f24a6..623e75f prompted one correction batch. See .agent-team/rustysplash-core/reviews/2026-12-20-p1-remediation.md for the original observations. No second review was requested.

- splash-engine/src/process.rs distinguishes failed waits from exits and rechecks the child before signalling. shutdown.rs retains join outcomes. engine.rs exposes confirmed shutdown. serving.rs bounds external status and release waiters using the existing 256-frame limit.
- splash-core/src/attach.rs disables redirects at the loopback trust boundary and accepts only expected readiness statuses. locate.rs uses the checked absolute filename. builder.rs exposes shutdown confirmation. managed.rs propagates overload and shutdown errors. discovery.rs reports failed removal. splash.rs adds try_shutdown while preserving shutdown.
- bins/rustysplashd/src/serve.rs reports failed cleanup. rustysplashd.example.yaml explains the Host restriction for Attach. splash-api/src/lib.rs drops duplicate Router annotations.
- features/src/bin/p1-host.rs returns failure when teardown fails. features/src/host.rs accounts for failed EOF shutdown except for the deliberate LIB-3 kill. features/tests/steps/world.rs counts forced cleanup even if the PID is gone afterwards.
- The OpenSpec designs for p1-core-library, p1-engine-supervisor, p1-server-and-cli, p1-behaviour-scenarios and p1r-lifecycle record these changes. No parent scenario or protected spec changes. No performance changes or additional features. The review found the failure paths by reading. Their behavior on macOS remains unverified.

Source inspection: git diff --stat -- crates bins features printed 16 files changed, 253 insertions(+), 94 deletions(-). See dependency-evidence.md for pinned calls.

### KBD handoff at revision 400

- kbd-apply end-task p1r-lifecycle 1.2 reported “Remaining tasks after task 2: 0 out of 2 — none”. The session log was appended. The external progress-memory transport reported “pk exited 1” and queued the receipt locally.
- kbd-apply reconcile --json for each phase reported clean true, drifted 0 and errors []. Runtime, projection and OpenSpec each reported child 9/9 and parent 28/29 tasks. KBD implementation counters are 8/8 and 7/8 changes respectively. The parent's remaining baseline depends on B4.
- kbd-spec-delta-digest.sh --phase for the child returned c547b381ef5334f26ef0bfe17a7f1121cdcce05861e48bee46bfbb656e139468. The parent returned 4667662735c3503f1210fc8380ebb93b02b215ec15900bb8f4b00d3b5d28b46f. Both match their own contracts. The parent amendment candidate preserves this digest.
- git diff --name-only a9f24a6 -- vendor/splash versions.toml .kbd-orchestrator/phases/phase-1-rust-server/{adopted-contract,contract-amendment-candidate}.json 'openspec/changes/p1-*/specs/**' printed no paths. The eight new child specs are bound separately.
- prometheus kbd phase validate-exit against amendments/return-to-parent.json printed {"phaseId":"phase-1-rust-server::p1-review-remediation","valid":true}. See .prometheus/gotchas.md for the local snapshot link required by this CLI. Validation grants no authority.
- prometheus kbd status --json returned revision 400, Execute in_progress on the child, null activePath.stageId and two unresolved approval-wait records. The activePath commit names the earlier activation. Use Git for the current source revision. The parent and child method indexes both report RESOLVED_REFERENCES. Phase disposition is OPEN for each. The run tracks evidence, certification and publication as PENDING.

The owner must sign the child return and the parent S1–S3 amendment separately. Clear the corresponding blocker after each signed decision is applied. Keep the inherited Phase 1 B4 run unused until the owner approves it with applications closed. There is no runtime verdict, completed child reflection or authorization to start a successor.
