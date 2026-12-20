# 0002. Phase 1 dependencies and working choices

Date: 2026-12-19. Status: **planned**. The pins below are a proposal. `versions.toml` is the authority and only the owner edits it; nothing here is in force until it is pasted there.

## Decided by the owner, 2026-12-19 ("Do as you recommend")

| Id | Decision |
|---|---|
| `KBD-SCOPE-phase-1-rust-server-reference` | P1 scenarios assert behaviour only. The first speeds measured through the Rust service become the baseline. Nothing is compared with the upstream Python server. |
| `KBD-SCOPE-phase-1-rust-server-model` | Phase 1 uses `mlx-community/Qwen4-35B-A3B-4bit`. |
| `KBD-SCOPE-phase-1-rust-server-salt` | With no tenants yet, every engine request carries one fixed server-generated cache salt per install. |

## Working choices made by the agent, open to correction

- **Binary names:** `rustysplashd` and `rustysplash`. Reason: upstream's engine binary is also called `splash`, and the two would collide on one machine. The owner did not rule on this.
- **Upstream test failures:** the kernel test failure and the oracle's "prompt ended right after prefill" are carried as known risks, not accepted ones. The first P1 scenario (a completion of more than one token) is the check that would expose the second.

## Proposed pins

Versions are the latest on crates.io as returned by `cargo search` on 2026-12-19 (measured). Fork commits are the heads of the two repositories on that date (measured). Toolchain: cargo and rustc 1.100.1; edition 2024.

```toml
[pins]
tokio = "1.54.2"
tokio-util = "0.7.20"
tokio-stream = "0.1.19"
futures = "0.3.34"
bytes = "1.12.2"
serde = "1.0.230"
serde_json = "1.0.157"
thiserror = "2.0.21"
tracing = "0.1.45"
tracing-subscriber = "0.3.24"
axum = "0.8.9"
tower = "0.5.3"
clap = "4.6.10"
uuid = "1.29.3"
rand = "0.10.5"
nix = "0.32.0"
tokenizers = "1.0.0"
minijinja = "3.1.0"       # chat template; feature `json` enabled 2026-12-20: the Qwen4 template uses `tojson` 8 times and the filter is off by default (read in minijinja-3.1.0/Cargo.toml and src/filters.rs)
serde-saphyr = "3.1.0"   # server configuration file (YAML); replaces toml on 2026-12-20 on the owner's instruction; cargo info
reqwest = "0.13.5"   # splash-core Attach mode (feature "attach"), the CLI, and scenarios
cucumber = "git:GQAdonis/cucumber@08b5448accc94b3cc63e7bd1a9a56c80e88f5389"   # 0.23.0
gherkin = "git:GQAdonis/gherkin@527dc26ea34798c740749acff293cf0ca795a874"     # 0.16.0
```

## Which crate uses what

| Crate | Dependencies |
|---|---|
| `splash-protocol` | bytes, serde, thiserror |
| `splash-engine` | splash-protocol, tokio, tokio-util, futures, nix, thiserror, tracing |
| `splash-chat` | tokenizers, minijinja, serde, serde_json, thiserror |
| `splash-core` | the three above, tokio, futures, rand, uuid, serde, tracing |
| `splash-api` | splash-core, axum, tower, tokio-stream, serde, serde_json |
| `rustysplashd`, `rustysplash` | splash-core, splash-api, clap, tokio, tracing-subscriber |
| `features` | cucumber, gherkin, reqwest, tokio |

## Unverified

- That `tokenizers` 1.0.0 and `minijinja` 3.1.0 reproduce what upstream gets from the Python `tokenizers` package and Jinja2 for the Qwen4 template. Upstream patches some templates through the Jinja2 AST (`chat_templates.py`); whether the Qwen4 template needs that is not yet read.
- That the cucumber fork at this commit builds with the gherkin fork at its commit. The cucumber fork carries a vendored copy of gherkin under `vendor/gherkin`.
- No crate's API has been read at these versions yet. That is done from current documentation during the spec.

## The uncomfortable thing

These are the newest releases, chosen by one `cargo search` each, and three of them (`tokenizers` 1.0, `minijinja` 3, `rand` 0.10) are major versions newer than most written examples. Under the project's method the code is not compiled until the phase boundary, so an API misread in any of them surfaces only then.
