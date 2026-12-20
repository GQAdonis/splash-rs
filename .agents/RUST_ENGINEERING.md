# Rust engineering standard

Read by every role that writes or reviews Rust in this repository. The skills
named here hold the detail; this file says which to load and what is not optional.
Project rules in `AGENTS.md`, the adopted phase contract and the dependency pins
win over any skill example.

## Before writing or reviewing

1. Load `ms-rust-guidelines` and `rust-skills`.
2. Load the topic skills for the code in front of you from the table below.
3. Confirm each external crate call against the pinned version: read the source
   under `~/.cargo/registry/src/` or fetch the docs for that version through
   Context7. Reading is allowed during generation; building is not (VLBV).
4. In your report, list every call you could not confirm. An unlisted guess is a defect.

## Skill routing

| Work | Skills |
|---|---|
| Any Rust design decision (API shape, errors, traits, modules, naming) | `ms-rust-guidelines`, `rust-skills`, `rustoria` |
| Workspace, features, manifests | `prometheus-rust-workspace`, `rust-cargo-feature-unification`, `ia-rust-systems` |
| Engine child process: spawn, timeouts, kill, stdin close | `rust-tokio-child-timeout-cleanup`, `rust-child-stdin-eof` |
| Framed reads and writes inside select! or timeout | `rust-tokio-cancellation-safe-io`, `rust-bufread-bounded-records`, `rust-bufwriter-finalization` |
| Channels and shared state (mpsc, watch, broadcast, Notify) | `rust-tokio-mpsc-send-cancellation`, `rust-tokio-watch-updates`, `rust-tokio-broadcast-lag`, `rust-tokio-notify-waiter-registration`, `rust-async-patterns` |
| Discovery record and lock files | `rust-file-lock-lifetime` |
| HTTP API: routes, extractors, state, errors, middleware order | `axum-development`, `axum`, `rust-tower-service-readiness` |
| Streaming text out of token bytes | `rust-utf8-incremental-decoding` |
| Configuration and command line | `rust-clap-config-precedence`, `ia-rust-systems (references/cli-tools.md)`, `domain-cli` |
| Logging and spans | `rust-tracing`, `rust-tracing-async-spans` |
| Security at the network boundary | `rust-security`, `security-and-hardening` |
| Performance work | `m10-performance`, `rust-profiling`, `flamegraphs`, `rust-skills (perf-`, `mem- and opt- rules)` |
| Lint and format policy | `rust-quality` |
| Review | `rust-code-review`, `tokio-async-code-review`, `serde-code-review`, `rust-testing-code-review`, `m15-anti-pattern`, `rust-review` |

## Rules that are not optional

- **Configuration.** One resolved configuration per binary, built in one place.
  Order, lowest to highest: built-in defaults, the YAML file, `RUSTYSPLASH_*`
  environment variables, command-line flags. Every setting is reachable from all
  three sources under the same name. Use clap value sources so a parser default
  never overrides a file or environment value (`rust-clap-config-precedence`).
  Unknown keys in the file are an error. The effective configuration can be printed
  without secrets.
- **Errors.** Library crates return typed errors (`thiserror`); binaries add
  context at the top. No `unwrap`, `expect`, `panic!` or fallible indexing on a
  request path. An `expect` elsewhere states the invariant that makes it safe.
- **Async.** No blocking call on an async worker. Every `select!` branch is
  cancellation-safe or the reason it need not be is written beside it. Every
  spawned task has an owner that joins or aborts it. Child processes are killed
  and reaped on every exit path.
- **Performance.** Nothing is allocated, cloned or locked per token without a
  reason. Buffers are reused on the frame path. A speed claim needs a measurement
  against the recorded baseline on the same Mac.
- **Privacy.** Prompt and completion content never reaches a log, a span field, an
  error message or a `Debug` output.
- **Lints.** `unsafe_code` is forbidden in the workspace. The boundary lint is
  `cargo clippy --workspace --all-targets -- -D warnings`.

## Vendored skills

Copied on 2026-12-20 into `.agents/skills/` and `.claude/skills/`, each with its
licence file. Scripts, tests and assets were left out; `ms-rust-guidelines` is
upstream `rust-guidelines` with only its `name` changed, to avoid a clash with a
skill of that name installed at user level.

| Skill | Source | Commit | Licence |
|---|---|---|---|
| rustoria | git@github.com:uswuth/rustoria | 619595f940ca | MIT |
| ms-rust-guidelines | git@github.com:badmachines/lang-guidelines (rust-guidelines) | 5f36c8288ff0 | MIT |
| ia-rust-systems | git@github.com:iliaal/whetstone (plugins/whetstone/skills/ia-rust-systems) | fffc46c8330b | MIT |
| rust-engineer | git@github.com:Jeffallan/claude-skills (plugin/skills/rust-engineer) | 3ec73623cbee | MIT |
| axum | git@github.com:claude-dev-suite/claude-dev-suite (skills/backend-frameworks/axum) | 05d18849e807 | MIT |
| rust-tracing | git@github.com:claude-dev-suite/claude-dev-suite (skills/observability/rust-tracing) | 05d18849e807 | MIT |
| rust-quality | git@github.com:claude-dev-suite/claude-dev-suite (skills/quality/rust-quality) | 05d18849e807 | MIT |
| rust-security | git@github.com:claude-dev-suite/claude-dev-suite (skills/security/rust-security) | 05d18849e807 | MIT |
| axum-development | git@github.com:sickn33/agentic-awesome-skills (skills/axum-development) | 72acc7330fc3 | MIT |
| rust-clap-config-precedence | git@github.com:sickn33/agentic-awesome-skills (skills/rust-clap-config-precedence) | 72acc7330fc3 | MIT |
| rust-tokio-child-timeout-cleanup | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-child-timeout-cleanup) | 72acc7330fc3 | MIT |
| rust-child-stdin-eof | git@github.com:sickn33/agentic-awesome-skills (skills/rust-child-stdin-eof) | 72acc7330fc3 | MIT |
| rust-tokio-cancellation-safe-io | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-cancellation-safe-io) | 72acc7330fc3 | MIT |
| rust-tokio-mpsc-send-cancellation | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-mpsc-send-cancellation) | 72acc7330fc3 | MIT |
| rust-tokio-watch-updates | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-watch-updates) | 72acc7330fc3 | MIT |
| rust-tokio-broadcast-lag | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-broadcast-lag) | 72acc7330fc3 | MIT |
| rust-tracing-async-spans | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tracing-async-spans) | 72acc7330fc3 | MIT |
| rust-utf8-incremental-decoding | git@github.com:sickn33/agentic-awesome-skills (skills/rust-utf8-incremental-decoding) | 72acc7330fc3 | MIT |
| rust-bufread-bounded-records | git@github.com:sickn33/agentic-awesome-skills (skills/rust-bufread-bounded-records) | 72acc7330fc3 | MIT |
| rust-tower-service-readiness | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tower-service-readiness) | 72acc7330fc3 | MIT |
| rust-cargo-feature-unification | git@github.com:sickn33/agentic-awesome-skills (skills/rust-cargo-feature-unification) | 72acc7330fc3 | MIT |
| rust-file-lock-lifetime | git@github.com:sickn33/agentic-awesome-skills (skills/rust-file-lock-lifetime) | 72acc7330fc3 | MIT |
| rust-tokio-notify-waiter-registration | git@github.com:sickn33/agentic-awesome-skills (skills/rust-tokio-notify-waiter-registration) | 72acc7330fc3 | MIT |
| rust-bufwriter-finalization | git@github.com:sickn33/agentic-awesome-skills (skills/rust-bufwriter-finalization) | 72acc7330fc3 | MIT |
| rust-code-review | git@github.com:existential-birds/beagle (skills/rust-code-review) | 5a130a94fec9 | Apache-2.0 |
| tokio-async-code-review | git@github.com:existential-birds/beagle (skills/tokio-async-code-review) | 5a130a94fec9 | Apache-2.0 |
| axum-code-review | git@github.com:existential-birds/beagle (skills/axum-code-review) | 5a130a94fec9 | Apache-2.0 |
| serde-code-review | git@github.com:existential-birds/beagle (skills/serde-code-review) | 5a130a94fec9 | Apache-2.0 |
| rust-testing-code-review | git@github.com:existential-birds/beagle (skills/rust-testing-code-review) | 5a130a94fec9 | Apache-2.0 |
| review-rust | git@github.com:existential-birds/beagle (skills/review-rust) | 5a130a94fec9 | Apache-2.0 |
| po4yka-rust-review | git@github.com:po4yka/rust-skills (skills/rust-review) | 3c5d19079456 | BSD-3-Clause |
| rust-crate-architecture | git@github.com:po4yka/rust-skills (skills/rust-crate-architecture) | 3c5d19079456 | BSD-3-Clause |
| rust-send-sync | git@github.com:po4yka/rust-skills (skills/rust-send-sync) | 3c5d19079456 | BSD-3-Clause |
| rust-error-handling | git@github.com:po4yka/rust-skills (skills/rust-error-handling) | 3c5d19079456 | BSD-3-Clause |
| rust-performance | git@github.com:po4yka/rust-skills (skills/rust-performance) | 3c5d19079456 | BSD-3-Clause |
| rust-hot-path | git@github.com:po4yka/rust-skills (skills/rust-hot-path) | 3c5d19079456 | BSD-3-Clause |
| rust-observability | git@github.com:po4yka/rust-skills (skills/rust-observability) | 3c5d19079456 | BSD-3-Clause |
| rust-cli | git@github.com:po4yka/rust-skills (skills/rust-cli) | 3c5d19079456 | BSD-3-Clause |
| rust-serde | git@github.com:po4yka/rust-skills (skills/rust-serde) | 3c5d19079456 | BSD-3-Clause |
| rust-lints | git@github.com:po4yka/rust-skills (skills/rust-lints) | 3c5d19079456 | BSD-3-Clause |
| cargo-workflows | git@github.com:po4yka/rust-skills (skills/cargo-workflows) | 3c5d19079456 | BSD-3-Clause |
| rust-discipline | git@github.com:po4yka/rust-skills (skills/rust-discipline) | 3c5d19079456 | BSD-3-Clause |
| code-review-skill | git@github.com:awesome-skills/code-review-skill (SKILL.md, assets, Rust and cross-language review guides only) | 4850184dfd77 | MIT |

The review skills (second block of the table) were added on 2026-12-20 for the
reviewer role; `po4yka-rust-review` is upstream `rust-review` with only its `name`
changed. The reviewer's order of use is in its role definition
(`.agent-team/rustysplash-core/team.json`, role `reviewer`).

Named in the routing table but installed at user level, not vendored here:
`rust-skills` (leonardomso/rust-skills), `rust-async-patterns`,
`rust-review`, the `m*` and `domain-*` skills, `rust-profiling`, `flamegraphs`.
A harness without them falls back to the vendored set.

## The uncomfortable thing

A skill is advice an agent may load and still not follow. None of this has been
shown to reduce build failures here; the only evidence will be the boundary run.
