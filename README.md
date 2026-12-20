# splash-rs (RustySplash)

Private, multi-user AI inference from one Mac, reached by a team over a
private network.

> **Status: planned.** Nothing is implemented yet. The design and plan are in
> [`docs/splash-rs-architecture-spec-plan.md`](docs/splash-rs-architecture-spec-plan.md).
> Phase 0 (Discovery and baseline) closed on 2026-12-19 with its exit unmet.
> Phase 1 (the Rust server) is being written; nothing has been built or run.

## Why

A team that wants private AI usually has to choose between sending its prompts
to a hosted model and buying every person a machine big enough to run one.
RustySplash takes a third path: one well-equipped Apple-silicon Mac serves the
whole team over a [Tailscale](https://tailscale.com)-compatible tailnet run by
Headscale. The model runs on hardware you own, and traffic never crosses the
public internet in the clear.

## Relationship to Splash

[Splash](https://github.com/incoai/splash) (Inco AI, Apache-2.0) is a local
inference engine for Apple silicon. It pairs trained DFlash2 draft models with
Metal kernels tuned for each Qwen model, and serves OpenAI- and
Anthropic-compatible APIs. It is built for one person on one Mac, and its server
and installer are Python.

RustySplash keeps the Splash engine exactly as it is (C++, Objective-C++ and
Metal, vendored at `vendor/splash` and built by its own Makefile) and rebuilds
everything around it in Rust, with no Python anywhere:

| What changes | How |
|---|---|
| Identity | Each user is a known identity (tailnet identity plus API keys) with their own limits. |
| Fairness | An admission "parking lot" keeps one heavy user from starving the others. |
| Privacy | Cached prompt state is salted per tenant, so it is never reused across users. |
| Resilience | Streams survive dropped connections on phones and hotel networks. |
| Install | One signed app or server binary; no Python environment. |

Single-user generation speed does not change: the Metal engine is untouched.
The claim is better service for many users at the same engine speed, measured
against an upstream baseline in Phase 0.

## Planned architecture

- **`rustysplashd`**: the Rust gateway (Tokio and Axum). It handles identity
  and policy, admission, the chat layer (templates, tools, constrained output,
  parsing), tenant state, and supervision of the native engine process.
- **`rustysplash`**: the CLI (`serve`, `models`, `status`, `users`, agent
  launchers).
- **`splash-core`**: a Rust library with the same capabilities and no network
  listener, for embedding.
- **Desktop app**: Tauri 2 with React 19 and Vite 8. It works as a host console
  on the inference Mac and as a client elsewhere.

Deployment modes: remote server on the tailnet, a loopback sidecar started by a
local application, or a Rust library that manages the engine as a child
process. The plan's Section 5 covers the crate layout and the request path.

## Roadmap

| Phase | Delivers |
|---|---|
| 0 | Discovery: engine protocol, Python inventory, performance baseline |
| 1 | A Rust server drives the engine for one user, with no Python running |
| 2a / 2b | OpenAI Chat Completions parity, then Responses, Anthropic Messages and the rest |
| 3 | Model management in Rust; Python removed |
| 4 | Multi-user: identities, quotas, fair scheduling, tenant isolation |
| 5 | Tailnet-grade remote serving and resumable streams |
| 6 | Desktop application |
| 7 | Signed, notarized packaging and release |
| 8 | In-process library (conditional, gated) |

Each phase ends in something a person can use, and is checked by behavior
scenarios at the end of the phase.

## Repository

| Path | Contents |
|---|---|
| `docs/` | Architecture spec and plan, decisions, discovery notes |
| `openspec/` | OpenSpec specs and change proposals |
| `.kbd-orchestrator/` | KBD process configuration and project constraints |
| `AGENTS.md` | Instructions for AI coding agents (`CLAUDE.md` links to it) |

## Working with AI coding agents

This repository is set up for Claude Code, Codex, OpenCode, Kimi Code, MiniMax
Code, Zed and Goose. All of them read [`AGENTS.md`](AGENTS.md). `CLAUDE.md` is
a symlink to it, so Claude Code reads the same file. Spec-driven changes go
through [OpenSpec](https://github.com/Fission-AI/OpenSpec); start one with
`/openspec-propose`.

## Credits and license

RustySplash builds on Splash by Inco AI, licensed under Apache-2.0; its engine
is vendored unchanged and credited in the notices. Splash's GGUF kernels include
MIT-licensed material from llama.cpp. Model weights keep their own licenses.
The license for this repository's own code has not been chosen yet.
