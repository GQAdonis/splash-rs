ASSESSMENT: phase-1-rust-server
Project: splash-rs (RustySplash)
Date: 2026-12-19
Codebase baseline: no product code exists; the repository holds a three-line `src/main.rs`, a dependency-free `Cargo.toml`, the vendored engine and the Phase 0 documents.
Cross-tool progress: none

USER OUTCOME
One person on the target Mac sends a chat request to a Rust server and reads Qwen4's reply as it streams, with no Python process running. It matters because every later phase (API parity, multi-user, tailnet) is built on this path, and because the owner accepts only behaviour shown through the Rust service.

IMPLEMENTATION STATUS
- Workspace scaffold (Section 5.3): MISSING — single package, no `crates/`, `bins/` or `features/`.
- splash-protocol: MISSING — specified by reading in `docs/discovery/engine-protocol.md` (protocol version 20, status schema 8); never exercised by a client of ours.
- splash-engine (supervisor, restart, status): MISSING — upstream behaviour documented from `supervision.py`.
- splash-chat, minimal (template, tokenize, plain parsing): MISSING — locations of upstream's logic are in `docs/discovery/python-inventory.md`.
- splash-api (chat completions, models, health, ready, status): MISSING.
- Server binary with sidecar mode and discovery record; CLI `serve`: MISSING.
- splash-core first cut (Managed, Attach, streaming, cancel, status): MISSING.
- Behaviour scenarios under `features/`: MISSING.
- Engine binary: DONE — built at `/Volumes/T7/Projects/references/splash/build/splash` from pin `4e1b206` (measured, make exit 0).
- Model files: DONE — Qwen4-35B-A3B 4-bit and 6-bit and three others under `/Volumes/T7/models`, installed with upstream tooling as the plan allows for this phase.

CROSS-TOOL PROGRESS
NONE — no cross-tool activity recorded.

SPEC GAP SUMMARY
- Reference for comparison: Section 9.1 names the upstream Python server as the reference. The owner ruled on 2026-12-19 that it is never run. Every "matches the reference" and "within tolerance of the baseline" clause in the P1 set has nothing to compare against. Owner decision needed (see OPEN DECISIONS 1).
- Baseline: Section 9.2 tolerances are "against the Phase 0 baseline". Phase 0 recorded no decode speed. Measured so far: weight load 40 to 44 s (4-bit), one 2048-token prefill at 2382.91 ms.
- Engine health: upstream's kernel tests fail one test here, and the runtime oracle fails one section ("prompt ended right after prefill") after 42 passing checks. Decode itself passed the oracle's checks. Cause of both failures is unverified.
- Protocol: section 16 of `engine-protocol.md` lists items settled only by a live client. They are Phase 1 work, and the source wins where it differs from the plan.
- Plan differences already recorded in `verification.md`: lanes 1 to 8 with default 4; image cache keyed by image, not by salt.
- Tokenizer and chat template: the plan says "tokenizer access" in Rust. Which crate and which template source is not pinned.
- Dependency pins: `versions.toml` is authoritative and has no pins. Agents may not edit it. Tokio, Axum, serde, the tokenizer crate and the cucumber and gherkin forks all need pins before code is written.
- Binary names: the plan uses `splashd` and `splash` as working names; AGENTS.md says the product binaries are `rustysplashd` and `rustysplash`, with the working names standing until Phase 7.
- Cache salt: AGENTS.md requires a server-derived tenant salt on every engine request. Phase 1 has one user and no tenants; the salt's Phase 1 value is undefined.

BUILD HEALTH
- build check: UNKNOWN — not run; VLBV defers builds to the phase boundary.
- known violations: NONE
- test coverage: NONE

CONSTRAINT CHECK
- AGENTS.md violations: NONE in the repository. Note: AGENTS.md still says "Status: planned … Work starts at Phase 0"; it is now stale.
- constraints.md violations: NONE

GOAL PROGRESS
- Workspace scaffold: NOT MET — nothing exists.
- splash-protocol: NOT MET.
- splash-engine: NOT MET.
- splash-chat minimal: NOT MET.
- splash-api: NOT MET.
- Server binary and CLI serve: NOT MET.
- splash-core first cut: NOT MET.
- P1 scenarios pass against the Rust service: NOT MET.
- Carried: owner review of the discovery documents: NOT MET.

RECALLED LESSONS
- "KBD assess summary for phase phase-0-discovery: … engine-protocol.md and python-inventory.md exist from an unpinned source copy and are unexercised" — both were since rewritten from the pinned source, but remain unexercised. Phase 1's first increment should exercise the protocol early in design review, since nothing runs before the boundary.
- Previous reflection: "The plan treated 'tests against the upstream server' as useful evidence. The owner's position is that only tests against the Rust service count." — this assessment proposes no check against the upstream server.
- Previous reflection: review route unresolved (JUDGE_MODEL_COLLISION) — still unresolved here.

Knowledge gaps: none recorded.

ADOPTED-OUTCOME INPUTS
- User operation: a user sends a streaming chat completion to the Rust server on loopback and receives tokens as server-sent events ending in a done event. Adopted by the owner's instruction to start Phase 1 under the plan.
- Observed baseline: no Rust service exists. Engine loads the 4-bit model in 40 to 44 s. Decode speed UNKNOWN. Time to first token UNKNOWN. Concurrency UNKNOWN.
- Desired observable result: the P1 scenarios in Section 9.3, plus (proposed, not adopted) a completion of more than one token as the first scenario.
- Supported environment: the one target Mac (M1 Max, 64 GB, macOS 27.3), engine pin `4e1b206`, model Qwen4-35B-A3B-4bit unless the owner chooses 6-bit.
- Required safety checks: no prompt or completion content in logs; engine not network-reachable; server binds loopback only in this phase; no Python process at run time.
- Exclusions: tools, structured output, vision (Phase 2a); model management (Phase 3); tenants, auth, scheduling (Phase 4); tailnet (Phase 5); desktop app (Phase 6); in-process engine (Phase 8).
- Risk acceptance: UNKNOWN — the owner has not said whether Phase 1 may proceed on an engine whose own tests fail in two places. Starting Phase 1 after seeing both results suggests acceptance; it is not recorded as such.
- Decision owner: Travis James.

OPEN DECISIONS FOR THE OWNER
1. What replaces "matches the reference" and "within tolerance of the baseline" in the P1 scenarios, given the Python server is never run and no decode baseline exists. Options: (a) first measured Rust-service figures become the baseline and P1 asserts behaviour only; (b) compare against upstream's native benchmark once it can be made to pass.
2. Dependency pins in `versions.toml`, which only the owner may edit.
3. Baseline model for Phase 1: 4-bit (loads and decodes here) or 6-bit (the plan's baseline; reported memory shortfalls).
4. Binary names for this phase: `splashd` and `splash`, or `rustysplashd` and `rustysplash`.
5. The Phase 1 cache salt value while there are no tenants.
6. Whether the two unexplained upstream test failures are accepted as known risks for this phase.

THE UNCOMFORTABLE THING
Under VLBV none of the Rust code runs until the phase boundary, and the protocol it implements has only ever been read, never spoken. The first time a Rust frame reaches the engine is also the acceptance run. If the reading of the protocol is wrong in one place, the whole boundary fails at once and the budget allows one repair.

ASSESSMENT COMPLETE
