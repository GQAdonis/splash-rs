# Codex brief for phase-1-rust-server (supplement to the generated handoff packet)

Written 2026-12-20 by the sending session (Claude Code). The generated packet beside this file is the position record;
this file says what to do and what not to trust.

## State in one paragraph

About 14,800 lines of Rust in crates/ (splash-protocol, splash-engine, splash-chat, splash-core, splash-api),
bins/ (rustysplashd, rustysplash) and features/ (cucumber scenarios). None of it has ever been compiled, linted or run.
Two builds were started and interrupted while compiling dependencies; neither reached a workspace crate. Runtime task
count is 28 of 29; the open task is p1-behaviour-scenarios/1.4, which waits for the acceptance run. Nothing is committed;
the worktree on main holds everything.

## Read, in this order

1. AGENTS.md (hard rules; VLBV: no cargo build/check/test/clippy until the boundary run the owner approves).
2. .agent-team/rustysplash-core/reviews/2026-12-20-phase-1-pre-boundary-review.md (the findings to act on).
3. .agents/RUST_ENGINEERING.md (the standard, the skill routing table, and the vendored skills under .agents/skills/).
4. .kbd-orchestrator/phases/phase-1-rust-server/adopted-contract.json (eight scenarios, the boundary packet, budgets).
5. openspec/changes/p1-*/design.md and specs/ for the area you touch.
6. docs/discovery/engine-protocol.md (wire facts) and docs/decisions/0002-phase-1-dependencies.md (pins).
7. .prometheus/gotchas.md and the last entry of .prometheus/session-log.md.

## What the owner has asked for

- Professional Rust that passes a rigorous review; configuration by defaults < YAML < RUSTYSPLASH_* < flags; performance.
- A first-run build failure that could have been foreseen is not acceptable. Confirm every external call against the
  pinned source (~/.cargo/registry/src, ~/.cargo/git/checkouts) before the build.
- Tests that do not exercise the Rust service prove nothing. Never run upstream Splash's Python server.
- Do not build until the owner says so. His last instruction on this was "do not build yet".

## Work queue (owner to confirm the order)

1. Fix the HIGH findings H1 to H7 in the review. H1, H2 and H7 are one change (an advisory lock on <home>/engine.lock).
2. Add the Send + Sync assertion for ChatTemplate (review, "Still unconfirmed").
3. Bring the owner these decisions before touching them: M3, M7, S1 to S3 (contract amendment), L4, and whether
   H4's Origin refusal suits the Phase 6 browser client.
4. MEDIUM findings M1, M2, M4, M5, M6, M8, M10, M12.
5. With the owner's go-ahead, and other applications closed: the boundary packet in the contract, in order, once.
   Evidence goes under docs/discovery/evidence/<date>-p1-boundary/. Record verdicts through the KBD CLI.
   A FAIL needs an owner-authorized B5 repair; budgets are repairAttempts 3, firstRunFailures 4.

## Facts you would otherwise have to rediscover

- Engine binary: /Volumes/T7/Projects/references/splash/build/splash (`splash serve-native MODEL_DIR …`). The vendored
  source is vendor/splash at 4e1b206cf26bef6f6b897a04bb91c05f39651b55; never modify it.
- Model: /Volumes/T7/Projects/references/splash/install/models/mlx-community/Qwen4-35B-A3B-4bit (31 GB). Models live in
  /Volumes/T7/models (HF_HUB_CACHE). Do not use the Hugging Face token without the owner's say-so.
- Host: Apple M1 Max, 64 GB. Swap was 12 GB used at 11:10 UTC on 2026-12-20; loading the model needs other apps closed.
- Toolchain: rust-toolchain.toml pins 1.100.1; edition 2024; resolver 3; unsafe forbidden; clippy all=warn, -D warnings at acceptance.
- Cargo.lock is stale (untracked; lists toml, not serde-saphyr). The first cargo command rewrites it; do not pass --locked.
- Engine stderr is discarded on the owner's instruction; engine failures show only as protocol events and exit status.
- versions.toml now holds the 22 pins; it and the root Cargo.toml agree. All are the newest published versions (checked 2026-12-20).
- Contract digest 40f81d48625a86c2b0d1d2be0a7d7198ca900b47c05f415d509822539b77dd8e; readiness check printed READY at 11:09 UTC.
  The design.md edits since (YAML, toolchain, stderr) are outside the spec digest.
- Known run-time risks carried from earlier: PROTO-1 may fail on golden request_image/request_score; upstream's own
  kernel test and oracle fail on this Mac for unexplained reasons; no SSE keep-alive; /status answers 503 before load.

## Open prerequisites on the Codex side

- kbd-apply, kbd-status and kbd-process-orchestrator were linked into ~/.codex/skills on 2026-12-20 (symlinks to
  ~/.prometheus/plugins/prometheus-skill-pack/current/skills/); the handoff dry run no longer reports them missing.
  The packet codex-20261220T113052Z.md was written before that and still lists them as missing.
- Role definitions for Codex are in .codex/agents/*.toml and were brought in line with the Claude ones on 2026-12-20.
- All reviews so far are by the same model family that wrote the code. An independent review by a different model
  has not happened; the external judge needs the owner's consent.

## Do not trust

- Any claim in this repository that something is verified. The only statuses that hold are planned and implemented.
- The reviewers' "no compile error found". Nobody has run the compiler on the workspace crates.
- `exactNextCommand` or the operator note in KBD projections as a work selector.
