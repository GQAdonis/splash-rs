# splash-rs: Architecture, Functional Specification and Implementation Plan

| | |
|---|---|
| **Project** | `splash-rs` ([GQAdonis/splash-rs](https://github.com/GQAdonis/splash-rs)) |
| **Owner** | Travis James |
| **Date** | 2026-12-10 |
| **Revision** | 2. Adds the three-tier embedding model (Decision D8), the `splash-core` library API (Section 7.11), sidecar attach rules, and conditional Phase 8. |
| **Status** | Planned. Nothing in this document is implemented yet. Section 11 decided 2026-12-18. |
| **Authorship** | Direction and design intent: Travis James. Drafting and source research: Claude (AI-assisted). |
| **Audience** | The agent project that will build and run this code, and the people reviewing it. |

---

## 1. Why this exists

A team that wants private AI has two bad options today. It can send its prompts, code and documents to a hosted model, or it can give every person a machine big enough to run a good model locally. The first gives up privacy. The second costs too much and leaves most of that hardware idle.

There is a third option: one well-equipped Mac that the whole team reaches over a private network. The model runs on hardware you own, nothing crosses the public internet in the clear, and each person gets fast answers from a laptop or phone that could never run the model itself.

Splash, an open-source engine from Inco AI, is currently the fastest way to run the Qwen model family on Apple silicon. It was built for one person on one Mac. `splash-rs` keeps the part of Splash that makes it fast and replaces everything around it so the same Mac can serve a group of people safely, fairly and reliably over a Tailscale-compatible private network (a tailnet) run by our Headscale fork.

**What changes for the people using it:**

- Each user is a known identity with their own limits, instead of everyone sharing one anonymous key.
- One heavy user cannot starve the others.
- One user's cached conversation state is never reused for another user.
- A dropped connection on a phone or hotel network does not throw away a long generation.
- The server installs and runs without a Python environment.

**What does not change:** single-user generation speed. The Metal engine is untouched, so one user on `splash-rs` should see the same tokens per second as on Splash. This document does not claim the Rust layer makes the model faster. It claims the system serves many users better at the same engine speed, and it says how that will be measured.

### How to read this document

| If you want | Read |
|---|---|
| The decisions and why | Sections 2 to 4 |
| How the pieces fit | Section 5 |
| What "better over the tailnet" means | Section 6 |
| Exactly what to build | Section 7 |
| The order to build it in, and how each phase is proven | Sections 8 and 9 |
| What is still unknown or needs Travis's decision | Sections 10 and 11 |

### Evidence labels

Claims in this document carry one of four labels so that nobody mistakes a plan for a fact.

- **[U]** Stated in upstream Splash documentation. The copies read were captured between September and early November 2026, before the Qwen4 releases (1.7.6 and later). Flags and internals may have changed. The fork's own source is the authority.
- **[B]** A third-party benchmark or user report. One source, not reproduced by us.
- **[D]** A design decision made in this document.
- **[V]** Must be verified in Phase 0 before work depends on it.

---

## 2. Goals and non-goals

### Goals

1. **G1. Zero Python.** No Python interpreter, package or script in the built, packaged or running product.
2. **G2. Engine-speed parity.** Single-stream decode, prefill and cached time-to-first-token within tolerance of upstream Splash on the same Mac, model and settings (tolerances in Section 9).
3. **G3. Multi-user serving.** Authenticated users and tenants, fair admission, quotas, isolation of cached state and stored responses.
4. **G4. Private remote access.** Reachable only over the tailnet by default, with identity tied to the tailnet and behavior tuned for remote and mobile links.
5. **G5. API compatibility.** OpenAI Chat Completions and Responses, and Anthropic Messages, at the level upstream Splash supports, so existing coding agents and SDKs work unchanged.
6. **G6. Desktop application.** A Tauri application with a React 19 and Vite 8 front end, replacing the upstream desktop app.
7. **G7. Three ways to deploy.** Remote server, sidecar to another application, and embeddable Rust library, from the same crates. Embedding comes in two forms: a library that manages the engine process for its host (committed), and a fully in-process library (conditional). See Decision D8.
8. **G8. Upstream stays cheap to track.** A new Splash engine release can be adopted without re-porting.

### Non-goals

- **NG1.** Rewriting the Metal kernels, operators, scheduler or model execution in Rust. See Decision D1.
- **NG2.** Supporting model families the engine does not support. Splash is a curated engine, not a general runtime.
- **NG3.** A public internet endpoint. See Section 6.5 for what to do if one is ever required.
- **NG4.** Training, fine-tuning or training new draft models.
- **NG5.** Non-Apple platforms for the server. Client mode of the desktop app may target other platforms later.

---

## 3. What Splash is today

This is the baseline the design starts from. All items are **[U]** unless marked.

### 3.1 Process model

- The launcher (`install/launcher.py`) starts a Python server, `python -m server.server`.
- The Python server starts a separate **native engine process** (`splash serve-native`) and talks to it over a **frame-based protocol**. If the engine fails, the server relaunches it.
- The transport and frame format are not described in the documentation read. **[V]**

This matters more than anything else in this section. The boundary between "Python" and "fast" is already a process boundary with a wire protocol. The Rust server can sit exactly where the Python server sits.

### 3.2 What is native and stays

| Path | Responsibility |
|---|---|
| `runtime/engine/` | Scheduling, memory admission, request state |
| `runtime/model/` | Target and draft model execution, vision |
| `runtime/ops/` | Operators (linear, MoE, paged attention) |
| `runtime/metal/` | Metal kernels and ABIs |
| `runtime/ane/` | Neural Engine client |

Build outputs include `build/splash.metallib` and `build/host-step.metallib`. Building needs Xcode 26 or later with Metal tools.

### 3.3 What is Python and gets replaced

| Path | Responsibility |
|---|---|
| `server/server.py` | HTTP routing and startup |
| `server/connections.py` | Ingress bounds (body size, upload timing, connection caps) |
| `server/errors.py` | Per-API error shapes |
| `server/frontend.py` | Request preparation and conversation history |
| `server/backend.py` | Native request lifecycles |
| `server/output.py` | Streamed and complete output parsing |
| `server/chat_format.py` | Chat formats |
| `server/constraints.py` | Token constraint compilation (grammars for tools and structured output) |
| `server/judgments.py` | Finite-choice scoring |
| `server/serve_options.py` | Serve flags |
| PDF workers | Page rendering to text plus image |
| `install/launcher.py` | Launcher |
| `install/models.py`, `upstream.py`, `hub.py`, `assembly.py`, `families.py`, `local.py`, `cached.py` | Model resolution, download, verification, local preparation, cache listing |

Where tokenization, sampling and image preprocessing live is not stated in what was read. **[V]**

### 3.4 Concurrency the engine already has

- Concurrent requests share decode steps as **lanes**. A decode step covers one to four lanes.
- Admission inside the engine is memory- and priority-aware. Requests carry a `priority` of `foreground`, `normal` or `background`.
- `--queue-size` (default 32) caps admitted requests, running or waiting. Excess requests get 503 with `Retry-After`.
- `--decode-share` (default 0.5) balances decode time against prefill time when both are pending.
- Prefill is sliced so other requests' decode steps can run between slices.
- Greedy output can change with the batch a request shares a step with, because kernel plans depend on batch width. Tests must not assert exact text under concurrency.

### 3.5 Caching and memory

- KV cache defaults to 8-bit. A prefix cache reuses earlier conversation state. Under memory pressure, reusable state spills to an SSD cache.
- `cache_salt` on a request isolates prefix caching to requests that share the same salt.
- A single planner sizes weights, experts, tables and KV from the Metal budget. `--max-memory` can only lower that budget.
- Default context is the native window when it fits; `--max-context` goes up to about 1,010,000 tokens.
- Idle release frees weights after 10 minutes by default.
- One server loads one model. Several models means several servers, each of which plans memory as if it owned the whole Mac.

### 3.6 Where single-user assumptions show

| Area | Upstream behavior | Problem with many remote users |
|---|---|---|
| Identity | None by default; one shared API key when enabled | Everyone is the same user |
| Fairness | One queue, three priorities chosen by the client | Any client can claim `foreground`; nothing limits a tenant |
| Prefix cache | Shared unless the client sends `cache_salt` | State from one user's prompt can be reused for another's |
| Stored responses | In-process store, 64 MiB, addressed by ID | Any key holder can fetch or delete any stored response |
| Disconnects | Client disconnect cancels inference | A network blip on a remote link discards the generation |
| Overload | 503 from the engine queue | Users see errors instead of an orderly wait |
| Admin routes | `/status`, `/metrics`, `/v1/memory/release` behind the same key | Any user can read load data or unload the model |
| Network | Binds `127.0.0.1`; `--host 0.0.0.0` opens the whole LAN | No way to say "tailnet only" |
| Runtime | Python 3.12 to 3.14 plus dependencies installed on first run | A second runtime to install, patch and secure |

---

## 4. Design decisions

### D1. Keep the native engine; replace everything around it

The engine source from the fork is vendored and built unchanged. Rust replaces the Python server, the Python installer and the desktop shell.

- **Why:** the token loop runs entirely inside the native engine. Speed comes from per-model Metal kernels, packed weight layouts and trained draft models. Porting the C++ that dispatches those kernels to Rust would cost months, add risk, and change nothing the GPU does.
- **Why it still meets "no Python":** the engine is C++, Objective-C++ and Metal. Python lives only in `server/` and `install/`.
- **Cost of the alternative:** upstream shipped several releases in the six days after Qwen4 launched, each with measurable gains. A ported engine is frozen on the day it forks.

### D2. Drive the engine as a supervised child process first

`splashd` spawns `serve-native`, speaks its frame protocol, and supervises restarts, as the Python server does today.

- **Why:** it is the boundary upstream already maintains, it isolates engine crashes from the server, and it makes engine upgrades a binary swap.
- **Later option:** an in-process binding through a C ABI (`splash-engine-sys`). This is Tier 3 in Decision D8 and is built only when its gate is met.
- **[V]** If Phase 0 finds the engine is loaded in-process by Python rather than spoken to over a transport, D2 flips to the C ABI path. The rest of the design is unaffected because both sit behind one `Engine` trait.

### D3. Two schedulers with separate jobs

- The **gateway scheduler** (`prometheus_parking_lot`) decides *who* may run and *when*: identity, tenant limits, priority class, deadlines, cancellation, orderly queueing.
- The **engine scheduler** decides *how* admitted work shares the GPU: lanes, batching, prefill slicing, memory.
- The gateway never admits more than the engine can hold, so the engine's own 503 path is never reached in normal operation.

The parking lot does not add throughput. The GPU sets the ceiling. What it adds is control over how that ceiling is shared.

### D4. Identity comes from the tailnet first, tokens second

On the tailnet, the connecting device already has a cryptographic identity. The gateway resolves the peer address to a tailnet user and node, then applies policy. API keys and JWTs are supported for clients that need them (SDKs, coding agents, and the Prometheus Fabric's `flint-gate` tokens).

### D5. The gateway owns everything that is per-user

Cache salts, stored responses, quotas, usage accounting and audit records are owned by the Rust gateway, keyed by tenant. The engine is treated as a shared, trusted compute resource with no notion of users.

### D6. Behavior is verified by differential comparison with upstream

The upstream Python server is the reference implementation. Phase-end behavior scenarios send the same requests to upstream Splash and to `splash-rs` and compare the results (Section 9). No unit-test suites are introduced unless Travis directs otherwise.

### D7. Build new, change nothing upstream needs

The vendored engine keeps its own Makefile and build process. `splash-rs` calls that build; it does not restructure it.

### D8. Three tiers of use, committed in order of cost

Other applications can use `splash-rs` inference in three ways. They are specified separately because they cost very different amounts to build and suit different hosts.

| Tier | What the host does | Engine runs | Commitment |
|---|---|---|---|
| **1. Server or sidecar** | Speaks HTTP to `splashd` | In `splashd`'s child process | Committed. Phases 1 to 5. |
| **2. Library, managed engine** | Links `splash-core`, calls a Rust API | In a child process that `splash-core` supervises | Committed. Delivered with Phase 1, extended as later phases land. |
| **3. Library, in-process** | Links `splash-core` with the `inproc` feature | Inside the host's own process | Conditional. Phase 8, behind a gate. |

**Why sidecar stays even with a library available.** A sidecar is the same `splashd` binary as the remote server, bound to loopback and started by a parent application, so it adds no separate code path. It is also the right answer whenever more than one application on a Mac wants inference:

- The engine plans memory as if it owned the machine. Two applications that each embed their own engine each load a full copy of the model and collide. Applications that share one sidecar share one engine and one admission queue.
- An engine fault takes down the sidecar, not the host application.
- Any language that speaks HTTP can use it, with no Rust bindings.
- A new engine release is a binary swap; host applications are not rebuilt.

**Why Tier 2 is nearly free.** Once Phase 1 exists, the crates below the HTTP layer already do everything a host needs. `splash-core` composes them behind a stable Rust API. The host gets native types, direct token streams and cancellation without HTTP, and still benefits from process isolation.

**Why Tier 3 is conditional.** It needs a C ABI over the vendored engine, which may or may not be possible without modifying upstream source, and it gives up crash isolation. Its benefits are a single binary and no serialization hop. The hop is expected to be negligible next to GPU time per token, but that is to be measured in Phase 0, not assumed.

**Gate for Tier 3.** Build it only when both are true:
1. Phase 0 finds the engine's entry points can be exposed through a C ABI without changing files under `vendor/splash`, or Travis approves a specific, minimal upstream change.
2. A named consumer needs a single binary, or Phase 0 measurement shows the process hop costs something a user would notice.

**One API for Tiers 2 and 3.** Both sit behind the same `splash-core` surface and the same `Engine` trait. A host switches tiers with a Cargo feature and a builder option, not a rewrite.

---

## 5. Architecture

### 5.1 Components

```mermaid
flowchart LR
  subgraph Clients["User devices on the tailnet"]
    A1["Desktop app, client mode"]
    A2["Coding agents and SDKs"]
    A3["Browser chat"]
  end

  subgraph Mac["Inference Mac"]
    subgraph Gateway["splashd (Rust, Tokio)"]
      N["Tailnet-only listener"]
      AU["Identity and policy"]
      API["API surface (Axum)"]
      SC["Admission (parking lot)"]
      CH["Chat layer: templates, tools, constraints, output parsing"]
      ST["Tenant state: response store, usage, stream buffers"]
      SUP["Engine supervisor"]
    end
    ENG["serve-native (C++ and Metal, unchanged)"]
    APP["Desktop app, host console"]
    MOD["Model manager (Rust)"]
  end

  A1 & A2 & A3 -- "WireGuard" --> N
  N --> AU --> API --> SC --> CH --> SUP
  API --- ST
  SUP -- "frame protocol" --> ENG
  APP -- "local admin API" --> API
  MOD --> ENG
```

### 5.2 Request path

```mermaid
sequenceDiagram
  participant C as Client
  participant G as Gateway
  participant P as Parking lot
  participant E as Engine

  C->>G: POST /v1/chat/completions (stream)
  G->>G: Resolve identity, tenant and policy
  G->>G: Render template, count tokens, compile constraints
  G->>P: Submit with cost, priority and deadline
  alt Capacity free
    P-->>G: Admitted
  else Capacity busy
    P-->>G: Parked
    G-->>C: Queue position events
    P-->>G: Admitted when capacity frees
  end
  G->>E: Start request (tenant cache salt, mapped priority)
  loop Generation
    E-->>G: Token frames
    G-->>C: Coalesced SSE events
  end
  E-->>G: Finished, usage and timings
  G->>P: Release units
  G->>G: Record usage, store response under tenant
  G-->>C: Final event
```

### 5.3 Workspace layout

```
splash-rs/
  Cargo.toml                  workspace root
  crates/
    splash-protocol/          frame codec and message types for the native engine
    splash-engine/            Engine trait, process supervisor, status model
    splash-models/            families, hub download, verification, local preparation, cache listing
    splash-chat/              tokenizer access, chat templates, request preparation,
                              output parsing, constraint compilation, image and PDF preparation
    splash-sched/             parking-lot integration, tenants, cost model, quotas
    splash-auth/              tailnet identity, API keys, JWT validation, policy
    splash-net/               bind policy, stream coalescing, resumable streams
    splash-api/               Axum routers: OpenAI, Anthropic, admin, health
    splash-core/              public library API that composes the above for embedding (Section 7.11)
    splash-engine-sys/        conditional, Phase 8: C ABI binding for the in-process engine
  bins/
    splashd/                  the server
    splash/                   CLI: serve, models, status, users, agent launchers
  app/                        Tauri application, React 19 and Vite 8 front end
  features/                   behavior scenarios (Gherkin) and their step definitions
  vendor/splash/              native engine source from the fork, built by its own Makefile
  docs/                       this document, discovery notes, decisions, runbooks
```

Dependency rule: `splash-protocol` and `splash-engine` know nothing about HTTP. `splash-api` is the only crate that depends on Axum. `splash-core` exposes the same capabilities without a network listener. This is what makes the three deployment modes one codebase.

### 5.4 Deployment modes

| Mode | What runs | Used for |
|---|---|---|
| **Remote server** | `splashd` as a launchd service on the inference Mac, bound to the tailnet | The team's shared endpoint |
| **Sidecar** | A parent application starts and stops `splashd` on the same machine, bound to loopback | The desktop app's host console; any local application in any language; several applications sharing one engine |
| **Library, managed engine** | A Rust application links `splash-core`, which supervises the engine as a child process | Rust hosts that want a native API and no HTTP listener |
| **Library, in-process** (conditional) | A Rust application links `splash-core` with the `inproc` feature; the engine is loaded into the host process | A single-purpose Rust application that owns the whole Mac and must ship as one binary |

**Choosing a mode.**

| Situation | Use |
|---|---|
| Users on other devices | Remote server |
| More than one application on the same Mac needs inference | Sidecar, shared |
| Host is not written in Rust | Sidecar |
| One Rust host, wants direct token streams, fine with a child process | Library, managed engine |
| One Rust host, must be a single binary | Library, in-process, if its gate is met |

**One engine per Mac.** In every mode, a second engine on the same machine competes for the same memory. Sidecar and library modes therefore check for a running `splashd` first (Section 7.11, FR-LIB-9) and attach to it instead of starting another engine, unless the host explicitly asks for its own with a memory cap.

### 5.5 Candidate libraries

These are starting points for the build agent to evaluate against current releases, not settled choices. Confirm current versions at project initialization.

| Need | Candidate |
|---|---|
| HTTP server | Axum on Tokio and Hyper, with Tower middleware |
| Admission | `prometheus_parking_lot` 0.3 (`runtime-tokio`; `embedded` for durable jobs) |
| Chat templates | `minijinja` |
| Tokenizer | `tokenizers` |
| Constrained decoding | A Rust grammar engine such as `llguidance`, or a direct port of `constraints.py` |
| Hub downloads | `hf-hub` |
| JWT | `jsonwebtoken` with JWKS fetch and cache |
| Metrics | `metrics` with a Prometheus exporter |
| Embedded storage | `redb` |
| Behavior scenarios | `GQAdonis/cucumber` and `GQAdonis/gherkin` forks (Section 11, item 9) |
| Desktop | Tauri 2, React 19, Vite 8 |

---

## 6. Remote serving over the tailnet

This section answers the question "why is the new design better as a remote server?" Each point names the upstream limitation, what `splash-rs` does about it, and why it matters for privacy or performance.

### 6.1 Summary

| Concern | Upstream Splash | splash-rs |
|---|---|---|
| Who is calling | Unknown, or one shared key | Tailnet user and device, optionally a token |
| Reachable from | Loopback, or the entire LAN | The tailnet interface only, by default |
| Sharing the GPU | First come, client-chosen priority | Per-tenant limits, server-assigned priority, orderly queue |
| Cached conversation state | Shared across callers unless the client opts out | Isolated per tenant, enforced by the server |
| Stored responses | One global store | Scoped to the tenant that created them |
| Lost connection | Generation cancelled | Generation continues for a grace period; the client resumes the stream |
| Long jobs | Client must hold a connection open | Submit now, collect later from a mailbox |
| Overload | 503 errors | Queue position updates, then 429 or 503 only at hard limits |
| Admin routes | Same key as users | Separate admin role, local or tagged devices only |
| Runtime to patch | Engine plus a Python environment | Engine plus one static Rust binary |
| Per-user visibility | None | Usage, latency and queue time per tenant |

### 6.2 Privacy

**Network boundary.** [D]
- The listener binds to the tailnet address only. Loopback is added for the local desktop app. Binding to all interfaces requires an explicit flag and prints a warning.
- The engine process is never network-reachable. Only the gateway talks to it.
- Traffic between a user's device and the Mac is encrypted end to end by WireGuard. When a relay is used, the relay sees ciphertext only.
- Headscale access rules restrict the service port to a named group or tag, so joining the tailnet is not by itself enough to reach the model.

**Identity.** [D]
- The gateway asks the local Tailscale daemon who owns the connecting address and receives the tailnet user and device. No password or key is typed by the user.
- Policy maps that identity to a tenant, a priority class and limits.
- API keys (hashed at rest) and JWTs (validated against a configured issuer) are accepted where a client cannot rely on tailnet identity alone, or where an application acts for several end users.
- **[V]** Confirm that the peer-identity lookup works against our Headscale fork, and which Tailscale client variant to run on the Mac. A headless server should run the system-daemon variant so the service is up before anyone logs in.

**Isolation between users.** [D]
- Every engine request carries a cache salt derived from the tenant, set by the server. A client-supplied salt is combined with the tenant salt, never substituted for it. One tenant's prefix state cannot be reused for another's, which also removes cache-timing as a way to learn about someone else's prompts.
- The response store (`previous_response_id`) moves into the gateway and is keyed by tenant. Fetching or deleting another tenant's response returns 404.
- The persistent SSD cache holds model state derived from user prompts. It stays off by default. If enabled, it must sit on an encrypted volume. **[V]** Check whether the engine can namespace the SSD cache by salt.
- Prompt and completion text are not logged. Logs and metrics carry identifiers, counts and timings only. A per-tenant debug flag can enable content logging for a bounded time and is itself audited.

**Administration.** [D]
- Status, metrics, memory release, model management and user management sit behind an admin role, granted to the local machine and to specific tagged devices.

### 6.3 Performance over a remote link

The engine's speed is unchanged. What changes is how much of that speed survives the network and how the system behaves when the network is imperfect.

**Direct paths.** [D]
- Tailscale-compatible clients connect directly when they can and fall back to a relay when they cannot. A relayed path adds latency and limits throughput.
- The gateway exposes, per connection, whether the peer is direct or relayed, and the desktop app shows it. A user on a relayed path gets an explanation instead of a mysteriously slow model.
- Runbook guidance: keep the Mac's UDP port reachable, and run a relay close to the users as a fallback rather than depending on a distant one.

**Streaming tuned for an encrypted tunnel.** [D]
- Token events are coalesced over a short window (default 20 ms, configurable, zero to disable) so each tunnel packet carries several tokens instead of one. At engine speeds above 100 tokens per second this cuts packet count substantially with no visible change to the reader.
- HTTP/2 is enabled so one connection carries many streams.
- Idle streams send heartbeat comments so intermediaries and mobile radios do not drop them during long prefill or queue waits.
- Response compression is offered for non-streaming bodies.

**Surviving disconnects.** [D]
- Upstream cancels inference when the client disconnects. That is right on loopback and wrong on a train.
- Each stream has an ID and a bounded replay buffer in the gateway. If the connection drops, generation continues for a grace period (default 30 seconds, per-tenant configurable). The client reconnects with the last event ID it saw and receives the rest.
- If nobody returns within the grace period, the request is cancelled and its units are released. An explicit client cancel is immediate.

**Asynchronous jobs.** [D]
- A request can be submitted for later collection. The result lands in a mailbox keyed by tenant, user and session, which is how the parking lot's resource pool already delivers outcomes.
- This suits long agent runs started from a phone, and it gives OpenAI Responses `background: true` (which upstream rejects) a real implementation.
- Durable queueing across restarts uses the crate's embedded lease queue. Delivery is at-least-once, so jobs carry idempotency keys.

**Orderly waiting.** [D]
- When capacity is busy, the client receives queue position and estimated wait as stream events instead of an error.
- Cached time-to-first-token matters more remotely than locally, because every follow-up turn pays the network round trip. Keeping each tenant's prefix state warm is therefore a scheduling input: a request that can resume from held state is preferred over one that needs a cold prefill, within the same priority class. The engine already favors this internally. **[V]**

**Keeping the Mac ready.** [D]
- In server mode, idle release is off by default and system sleep is prevented, so the first request after a quiet hour does not pay a reload.

### 6.4 What "better" will be measured against

Phase 5 produces a short report comparing upstream Splash and `splash-rs` on the same Mac and tailnet:

- Time-to-first-token and tokens per second as seen by a remote client, direct and relayed.
- Fairness: with one tenant saturating the server, the latency of a second tenant's short request.
- Isolation: a second tenant never receives a cache hit on the first tenant's prefix.
- Resilience: a stream interrupted mid-generation completes after reconnect.

Until that report exists, every claim in this section is a design intent, not a result.

### 6.5 If a public endpoint is ever needed

Not in scope. If it becomes necessary, the right shape is a hardened reverse proxy at the edge that authenticates with JWTs and forwards over the tailnet to the Mac. The Mac itself still never listens on a public interface.

---

## 7. Functional specification

Requirement IDs are stable so that behavior scenarios and plan items can reference them.

### 7.1 Engine supervision

- **FR-ENG-1.** Start the native engine with the configured model, draft, context and memory options, and wait for readiness.
- **FR-ENG-2.** Speak the engine's frame protocol for: start request, token output, cancel, status, memory release, shutdown.
- **FR-ENG-3.** Restart policy equivalent to upstream: immediate restart on first failure, delayed restart on a repeat within 60 seconds, stop after a third, with requests receiving `engine_recovering` or `engine_failed`.
- **FR-ENG-4.** Treat an unanswered status request (30 seconds) as an engine failure.
- **FR-ENG-5.** Surface the engine's memory plan, context bounds, cache state and thermal state through the status model.
- **FR-ENG-6.** One `Engine` trait with a process implementation now and room for an in-process implementation later.

### 7.2 Model management

- **FR-MOD-1.** Resolve a model reference (`OWNER/REPO:VARIANT`, MLX repository, or local path) to a family and its matching draft model.
- **FR-MOD-2.** Download target, draft, vision and tokenizer artifacts with resume, progress events and hash verification.
- **FR-MOD-3.** Refuse unsupported layouts before downloading, with a reason.
- **FR-MOD-4.** Prepare local files without any network request; a missing draft is an error with instructions, never an implicit download.
- **FR-MOD-5.** List cached models with sizes and allow removal.
- **FR-MOD-6.** Offline mode that uses only what is installed.
- **FR-MOD-7.** Emit progress as structured events for the desktop app and CLI.

### 7.3 Chat layer

- **FR-CHAT-1.** Render conversations with the model's chat template, including tools, reasoning controls and template variables, byte-identical to upstream for the same input.
- **FR-CHAT-2.** Tokenize, detokenize and count tokens, including image placeholders.
- **FR-CHAT-3.** Parse streamed and complete output into content, reasoning and tool calls for each API shape.
- **FR-CHAT-4.** Compile grammars for forced tool choice, strict tools, disabled parallel calls and JSON schema output, with upstream's limits (64 nesting levels, no remote references).
- **FR-CHAT-5.** Coerce tool argument values to declared JSON types.
- **FR-CHAT-6.** Prepare images (JPEG, PNG, WebP, GIF; size, pixel and aspect limits) and PDFs (per-page text plus image).
- **FR-CHAT-7.** Apply sampling parameters and their validation ranges per API.

### 7.4 API surface

Parity target is the upstream API as documented. **[U]**

| Route | Purpose | Phase |
|---|---|---|
| `POST /v1/chat/completions` | OpenAI Chat Completions, streaming and complete | 1, extended in 2a |
| `POST /v1/completions` | Legacy text completions | 2b |
| `POST /v1/responses`, `GET` and `DELETE /v1/responses/{id}` | OpenAI Responses with tenant-scoped store | 2b, scoped in 4 |
| `POST /v1/messages` | Anthropic Messages | 2b |
| `POST /v1/messages/count_tokens`, `POST /v1/chat/completions/count_tokens` | Token counts without inference | 2b |
| `GET /v1/models`, `GET /v1/models/{id}` | Served model, aliases, context limit, reasoning efforts | 1 |
| `POST /tokenize`, `POST /apply-template` | Utilities | 2b |
| `POST /v1/judgments` | Finite-choice scoring | Out of scope (Section 11, item 6) |
| `POST /v1/systemone` | Third-party SDK compatibility | Out of scope (Section 11, item 6) |
| `GET /health`, `GET /ready` | Liveness and readiness, unauthenticated | 1 |
| `GET /status`, `GET /metrics`, `POST /v1/memory/release` | Admin only | 1, restricted in 4 |
| `GET /` | Web chat page | Upstream page from 2; React client build from 6 (Section 11, item 7) |

- **FR-API-1.** Error shapes per API family match upstream, including status codes and `Retry-After`.
- **FR-API-2.** Documented upstream rejections are preserved (for example `logprobs`, `n` other than 1, image URLs).
- **FR-API-3.** Ingress limits match upstream defaults: body size, upload inactivity, JSON depth, connection cap.
- **FR-API-4.** Usage and timing fields match upstream so clients that read them keep working.

New routes introduced by this project:

| Route | Purpose | Phase |
|---|---|---|
| `GET /v1/streams/{id}` | Resume an interrupted stream from a given event ID | 5 |
| `POST /v1/jobs`, `GET /v1/jobs/{id}`, `GET /v1/mailbox` | Submit asynchronously and collect later | 5 |
| `GET /v1/me` | Caller's identity, tenant, limits and current usage | 4 |
| `/admin/v1/tenants`, `/admin/v1/users`, `/admin/v1/keys`, `/admin/v1/policy` | Tenant, user, key and policy management | 4 |
| `/admin/v1/engine`, `/admin/v1/models` | Engine lifecycle and model management | 3 |
| `GET /admin/v1/connections` | Live connections with direct or relayed path | 5 |

### 7.5 Identity, policy and quotas

- **FR-AUTH-1.** Resolve tailnet peer identity for every connection that arrives on the tailnet interface.
- **FR-AUTH-2.** Accept `Authorization: Bearer` and `x-api-key` credentials: API keys issued by the gateway, and JWTs validated against a configured issuer and audience.
- **FR-AUTH-3.** Map identity to tenant, role (`user`, `admin`) and policy.
- **FR-AUTH-4.** Policy fields per tenant and per user: priority class, concurrent requests, maximum context, maximum output tokens, tokens per minute, tokens per day, allowed models, stream grace period, content-logging flag.
- **FR-AUTH-5.** Requests over a rate limit receive 429 with `Retry-After`. Requests that can never fit (context over the tenant's limit) receive 400 immediately.
- **FR-AUTH-6.** The client-supplied `priority` field can lower a request's priority, never raise it above the tenant's class.
- **FR-AUTH-7.** Every admin action is written to an audit log.

### 7.6 Admission and scheduling

**Cost model.** [D]

| Resource kind | Capacity | Cost per request |
|---|---|---|
| `lanes` | Engine decode lanes available (upstream documents one to four per step) **[V]** | 1 per active generation |
| `context_tokens` | The engine's planned context budget across lanes, read from status | Prompt tokens plus the output cap |
| `prefill_tokens` | A rate, to stop one huge prompt monopolizing prefill slices | Uncached prompt tokens |

- **FR-SCHED-1.** A request is admitted only when it fits every limited kind and nothing of higher priority is ahead of it.
- **FR-SCHED-2.** Parked requests start in priority order, then submission order.
- **FR-SCHED-3.** Per-tenant concurrency is enforced before submission so one tenant cannot fill the queue.
- **FR-SCHED-4.** A request larger than total capacity is rejected at submission.
- **FR-SCHED-5.** Each admitted request has a time budget. Overdue work is cancelled in the engine and its units are released.
- **FR-SCHED-6.** Units are held for the full life of a stream, including the disconnect grace period, and released on completion, cancel or expiry.
- **FR-SCHED-7.** Tenant priority class maps to the engine's `foreground`, `normal` and `background`.
- **FR-SCHED-8.** The engine's own queue size is configured at or above the gateway's maximum admitted count.
- **FR-SCHED-9.** Queue depth, wait time and admitted units are exported per tenant.
- **FR-SCHED-10.** Graceful shutdown drains to a deadline, then reports completed, cancelled and unsettled work.

**Open design point.** The parking lot orders by priority then submission time. Fair sharing *between tenants of the same priority* is not something its README describes. **[V]** Check whether 0.3's per-kind limits can express a per-tenant kind. If not, the preferred fix is to add tenant-fair dispatch to the crate itself rather than work around it in `splash-sched`.

**Streaming and the pool.** Token streaming uses a Tokio channel from the executor to the HTTP response while the executor holds its units. The pool's mailbox carries the final outcome and serves the asynchronous job path. **[V]** Confirm this against the 0.3 API before building on it.

### 7.7 Network behavior

- **FR-NET-1.** Bind policy: `tailnet` (default in server mode), `loopback` (default in sidecar mode), `all` (explicit, with warning).
- **FR-NET-2.** Host and Origin checks equivalent to upstream, extended to accept the Mac's tailnet names.
- **FR-NET-3.** Stream coalescing window, heartbeat interval and replay buffer size are configurable.
- **FR-NET-4.** Stream resume by event ID within the grace period.
- **FR-NET-5.** Connection path (direct or relayed) is reported per connection.
- **FR-NET-6.** TLS is optional on the tailnet, since the tunnel already encrypts; it is supported for clients that require HTTPS.

### 7.8 Desktop application

One Tauri application with two modes.

**Host console** (on the inference Mac):
- Start, stop and restart the server; show engine state, memory plan and thermal state.
- Browse, download, verify and remove models with progress.
- Manage tenants, users, keys and limits.
- Live view: active lanes, queue, tokens per second, per-tenant usage, connection paths.
- First-run setup: choose model, confirm tailnet binding, create the first admin.

**Client** (on a user's device):
- Add a server by tailnet name; show identity, limits and current usage from `/v1/me`.
- Chat with streaming, reasoning display, images and PDFs.
- Show queue position while waiting, and whether the link is direct or relayed.
- Resume interrupted streams automatically; collect asynchronous jobs from the mailbox.
- One-click configuration of installed coding agents to use the server, the equivalent of upstream's `splash claude` and similar.

- **FR-APP-1.** The front end talks to the Rust core through Tauri commands and events in sidecar mode, and through the HTTP API in client mode, behind one TypeScript interface.
- **FR-APP-2.** No secret is stored in front-end storage. Keys live in the system keychain.

### 7.9 Configuration

A single TOML file with environment and flag overrides. Illustrative:

```toml
[server]
bind = "tailnet"            # tailnet | loopback | all
port = 8000
http2 = true

[engine]
binary = "vendor/splash/build/splash"
model = "unsloth/Qwen4-35B-A3B-GGUF:UD-Q6_K_XL"
max_context = "256K"
idle_release = "off"
kv_format = "int8"

[admission]
lanes = "auto"              # read from engine status
max_parked = 64
default_deadline = "10m"

[streaming]
coalesce_ms = 20
heartbeat = "15s"
grace = "30s"
replay_buffer = "4M"

[identity]
tailnet_whois = true
jwt_issuer = ""             # set to enable JWT validation
jwt_audience = ""

[tenants.default]
priority = "normal"
max_concurrent = 2
max_context = "128K"
tokens_per_minute = 200000

[privacy]
log_content = false
persistent_cache = false
```

### 7.10 Non-functional requirements

- **NFR-1. Speed parity.** See tolerances in Section 9.
- **NFR-2. Overhead.** Gateway adds no more than 5 ms to time-to-first-token on loopback at one user, and no more than 2% to decode throughput at four concurrent users, versus the Python server.
- **NFR-3. No Python.** A packaged install contains no Python interpreter or `.py` file, verified by inspection of the bundle.
- **NFR-4. Crash containment.** An engine crash does not take down the gateway; queued requests survive an engine restart where the engine supports it.
- **NFR-5. Soak.** Eight hours of mixed multi-tenant load with no leak of admission units, memory growth within a stated bound, and no stuck streams.
- **NFR-6. Observability.** Prometheus metrics for requests, admission, queue time, per-tenant tokens, engine state; structured logs with request and tenant IDs.
- **NFR-7. Upgradeability.** Adopting a new upstream engine tag is a documented procedure that touches `vendor/splash` and, only if the frame protocol changed, `splash-protocol`.
- **NFR-8. Licensing.** Apache-2.0 notices and third-party notices from upstream are preserved and shipped; modifications are stated.
- **NFR-9. Library footprint.** With default features off, `splash-core` does not compile Axum, the scheduler, identity or network crates into the host.
- **NFR-10. Library parity.** Generation through `splash-core` meets the same speed tolerances as the server (Section 9.2).

### 7.11 Library API (`splash-core`)

This is the surface other Rust applications depend on. It is the same for the managed-engine and in-process tiers. Signatures below show shape and intent; the build agent settles exact types.

```rust
// Illustrative shape, not final signatures.
let splash = Splash::builder()
    .model("unsloth/Qwen4-35B-A3B-GGUF:UD-Q6_K_XL")
    .engine(EngineMode::Managed)        // Managed | Attach | InProcess
    .max_memory("64G")
    .max_context(128_000)
    .build()
    .await?;

let mut stream = splash
    .chat(ChatRequest::new(messages).tools(tools).reasoning(Effort::High))
    .await?;

while let Some(event) = stream.next().await {
    match event? {
        Event::Reasoning(text) => { /* ... */ }
        Event::Content(text)   => { /* ... */ }
        Event::ToolCall(call)  => { /* ... */ }
        Event::Done(usage)     => break,
    }
}

splash.shutdown().await?;
```

**Requirements**

- **FR-LIB-1. Lifecycle.** Build, wait for readiness, and shut down cleanly. Dropping the handle without shutdown still stops a managed engine.
- **FR-LIB-2. Generation.** Chat and raw completion, streaming and complete, with tools, structured output, reasoning controls, images and PDFs, using the same chat layer as the server.
- **FR-LIB-3. Typed events.** Streams yield typed events for content, reasoning, tool calls, progress and completion with usage and timings. No HTTP or server-sent-event types appear in the public API.
- **FR-LIB-4. Cancellation.** Dropping a stream or calling cancel stops generation in the engine and frees its resources.
- **FR-LIB-5. Utilities.** Tokenize, detokenize, count tokens, render a template.
- **FR-LIB-6. Status.** Engine state, memory plan, context bounds and cache state as typed values, plus a subscription for state changes.
- **FR-LIB-7. Models.** Resolve, install, verify, list and remove models with progress callbacks, or accept a prepared local path.
- **FR-LIB-8. Engine modes.**
  - `Managed`: `splash-core` spawns and supervises the engine process, with the restart policy from Section 7.1.
  - `Attach`: connect to a `splashd` already running on this Mac.
  - `InProcess`: load the engine into the host process. Available only with the `inproc` feature (Phase 8).
- **FR-LIB-9. One engine per Mac.** `splashd` and managed hosts publish a discovery record (a lock file with address and process ID under the user's application-support directory). `Managed` mode checks for it first and, by default, attaches rather than starting a second engine. A host that needs its own engine must say so and supply a memory cap.
- **FR-LIB-10. Optional layers.** Cargo features select what is compiled in:

| Feature | Adds | Default |
|---|---|---|
| `managed` | Process supervisor | On |
| `models` | Download and verification | On |
| `sched` | Parking-lot admission for hosts that serve several callers | Off |
| `http` | The Axum routers, so a host can mount the API in its own server | Off |
| `inproc` | In-process engine binding | Off; Phase 8 |

- **FR-LIB-11. Artifacts.** In managed mode the host must ship the engine binary and its Metal libraries. `splash-core` locates them through, in order: an explicit path, a path relative to the host executable or application bundle, then a configured install directory. A missing artifact is a clear startup error.
- **FR-LIB-12. Runtime.** The API is async on Tokio. It does not create its own runtime when the host already has one.
- **FR-LIB-13. Stability.** The public API follows semantic versioning. Engine protocol types are not re-exported.
- **FR-LIB-14. Platform.** The crate compiles on other platforms with engine modes other than `Attach` disabled, so a cross-platform host can link it and use a remote or local server where no engine can run.

**Sidecar requirements**

- **FR-SIDE-1.** `splashd` started with `--sidecar` binds loopback only, picks a free port if none is given, and writes the discovery record.
- **FR-SIDE-2.** It exits when its parent process exits, unless started with `--detach`.
- **FR-SIDE-3.** A second sidecar start on the same Mac attaches the caller to the first instead of loading a second engine.
- **FR-SIDE-4.** Local callers are trusted as one tenant by default; the multi-user layer can be enabled for a sidecar that serves several local applications.

---

## 8. Implementation plan

Phases follow Value-Led Behavioral Verification: each phase ends in something a person can use, and is proven at the end of the phase by behavior scenarios tied to that value. No intermediate test gates.

Sizes are relative (S, M, L) and assume an agent team working from this document with the fork's source available. They are judgments, not measurements, and Phase 0 can change them.

### Phase 0. Discovery and baseline (S)

**Value:** every later phase builds on facts from the fork instead of on documentation that predates Qwen4.

**Prerequisite:** the Splash fork must be readable by the build agent. Fork it under the `GQAdonis` GitHub account and vendor it at `vendor/splash` as a git submodule (Section 11, item 1).

**Work:**
1. Build the vendored engine with its own Makefile on the target Mac. Record toolchain versions.
2. Document the server-to-engine boundary: transport, framing, every message type, lifecycle, error and restart behavior. Output: `docs/discovery/engine-protocol.md`.
3. Inventory the Python: each module's responsibilities, size, external dependencies and what it calls natively. Locate tokenization, sampling, image preprocessing and weight conversion. Output: `docs/discovery/python-inventory.md`.
4. Record the baseline on the target Mac with unmodified upstream Splash and the chosen Qwen4 file: decode and prefill at short, 32K and 128K prompts; cached time-to-first-token; aggregate and per-stream throughput at 1, 2, 4 and 8 concurrent requests; memory plan. Output: `docs/discovery/baseline.md`.
5. Capture reference transcripts from the upstream server for the scenario set in Section 9: raw requests, raw responses, rendered prompts.
6. Verify each **[V]** item in this document and record the answer in `docs/discovery/verification.md`.
7. Check the licenses of the DFlash2 draft models that will be served, including whether they may be redistributed inside another application.
8. Assess the in-process path for Decision D8: which engine entry points a C ABI would need, whether they can be exposed without changing vendored files, and what the process hop costs per token and per request. Output: `docs/discovery/inprocess-feasibility.md` with a go, no-go or needs-upstream-change finding.

**Exit:** the four discovery documents exist; D2 is confirmed or flipped; the baseline is recorded; Travis has reviewed the open decisions in Section 11.

### Phase 1. A Rust server drives the engine (M)

**Value:** one user chats with Qwen4 through a Rust server, with no Python process running, at engine-speed parity.

**Work:** workspace scaffold; `splash-protocol`; `splash-engine` with supervision; minimal `splash-chat` (template render, tokenize, plain output parsing); `splash-api` with chat completions (text, streaming and complete), models, health, ready, status; `splashd` including `--sidecar` and the discovery record; `splash serve`; first cut of `splash-core` with `Managed` and `Attach` modes, lifecycle, streaming text generation, cancellation and status.

**Exit scenarios:** P1 set in Section 9, including the sidecar and library scenarios. Models are still installed with upstream tooling in this phase.

**Library through later phases.** `splash-core` gains each capability in the phase that builds it: tools, structured output and vision in Phase 2a; model management in Phase 3; the optional `sched` feature in Phase 4. Each of those phases adds a library scenario to its exit set.

### Phase 2. Full API parity (L), in two parts

Phase 2 is split so the Universal Agent Runtime (UAR) can run on RustySplash before the rest of the API lands. UAR calls only streaming Chat Completions and the model list (`docs/discovery/uar-integration.md`). Decided by Travis, 2026-12-18. The scope of Phase 2 as a whole is unchanged.

#### Phase 2a. Chat Completions parity (M)

**Value:** UAR agents, and any client that speaks only OpenAI Chat Completions, run on RustySplash unchanged.

**Work:** tools and tool-call parsing, including streamed tool-call deltas; `tool_choice` and `parallel_tool_calls`; constraint compilation for forced and strict tools and `response_format` JSON schema; reasoning controls (`reasoning_effort`, `enable_thinking`, `preserve_thinking`, `reasoning_content`); images and PDFs; `stream_options.include_usage`, usage and timings; error shapes; ingress limits. `GET /v1/models` stays answerable without credentials on loopback, because UAR probes it that way before making a local provider its default.

**Exit scenarios:** P2a set. Differential comparison against the reference transcripts for Chat Completions; a UAR agent with tools completes a scripted task against a RustySplash provider entry.

**Risk note:** constraint compilation and output parsing are the hard parts, and they land here.

#### Phase 2b. Remaining API surfaces (M)

**Value:** existing coding agents and SDKs that use Responses or Anthropic Messages work against RustySplash unchanged.

**Work:** Responses with store; Anthropic Messages; legacy completions; count-tokens, tokenize, apply-template; upstream chat page served unchanged.

**Exit scenarios:** P2b set. Differential comparison against the reference transcripts for each API family; at least two real coding agents complete a scripted task.

### Phase 3. Model management in Rust; Python removed (M)

**Value:** a clean Mac goes from nothing to serving with one binary and no Python.

**Work:** `splash-models`; `splash models` commands; admin model routes; progress events; offline mode; remove every Python path from build and packaging.

**Exit scenarios:** P3 set, including bundle inspection for NFR-3.

### Phase 4. Multi-user (M)

**Value:** several people share the Mac with their own identities and limits, and none can degrade or observe another.

**Work:** `splash-auth` (API keys, JWT, roles, policy); `splash-sched` with the parking lot and cost model; per-tenant cache salt; tenant-scoped response store; usage accounting; admin routes; `/v1/me`; per-tenant metrics; audit log.

**Exit scenarios:** P4 set: fairness, isolation, quota and overload behavior.

### Phase 5. Tailnet-grade remote serving (M)

**Value:** remote and mobile users get a private, resilient connection, and we have numbers showing how it compares with upstream.

**Work:** tailnet bind policy and identity lookup; Headscale access-rule template; coalescing, heartbeat, HTTP/2; resumable streams; asynchronous jobs and mailbox; connection-path reporting; launchd service; runbook for direct paths and relay placement; the comparison report from Section 6.4.

**Exit scenarios:** P5 set, run from a second device over the real tailnet.

### Phase 6. Desktop application (M)

**Value:** the server is operated and used without a terminal.

**Work:** Tauri shell; React 19 and Vite 8 front end; host console and client mode per Section 7.8; keychain storage; agent configuration helpers.

**Exit scenarios:** P6 set. This phase can start in parallel with Phase 4 once the admin and status APIs are stable.

### Phase 7. Packaging and release (S)

**Value:** a signed, installable product and a repeatable release.

**Work:** signed and notarized app bundle containing `splashd`, the engine binary and Metal libraries; server-only install path; upgrade procedure for the vendored engine; release checklist; notices.

**Exit scenarios:** P7 set: clean-machine install, upgrade with a new engine tag, rollback.

### Phase 8. In-process library (M, conditional)

**Gate:** both conditions in Decision D8 are met and Travis approves starting.

**Value:** a Rust application ships as a single binary with the engine inside it.

**Work:** `splash-engine-sys` C ABI binding; in-process implementation of the `Engine` trait; the `inproc` feature and `InProcess` mode in `splash-core`; build integration that links the engine and embeds or locates the Metal libraries; fault-handling policy, since an engine fault now ends the host process.

**Exit scenarios:** P8 set. The same library scenarios as Tier 2 pass with only the engine mode changed.

**If the gate is not met,** this phase is not built, and Tier 2 remains the embedding path.

### Later, when needed

- **Several engines on one Mac**, each with an explicit memory budget, admitted through a shared `metal_memory` resource kind.
- **Durable queue on Postgres** for deployments that outgrow the embedded store.

### Dependencies between phases

```mermaid
flowchart LR
  P0["0 Discovery"] --> P1["1 Rust server"]
  P1 --> P2a["2a Chat Completions parity"]
  P2a --> P2b["2b Other API surfaces"]
  P1 --> P3["3 Models, no Python"]
  P2b --> P4["4 Multi-user"]
  P3 --> P7["7 Packaging"]
  P4 --> P5["5 Tailnet"]
  P4 --> P6["6 Desktop app"]
  P5 --> P7
  P6 --> P7
  P3 -. "gate met" .-> P8["8 In-process library"]
```

---

## 9. Verification

### 9.1 Method

- Behavior scenarios in Gherkin under `features/`, run at the end of each phase and before any deployment.
- The upstream Python server is the reference. Where a scenario says "matches the reference", the same request is sent to both and the results compared.
- **Comparison rules.** Rendered prompts and token counts must match exactly. Complete responses at temperature zero with one request in flight must match in content. Under concurrency, compare structure and validity only (well-formed tool calls, schema-valid JSON, correct event order), because the engine's output can vary with batch composition.
- A passing scenario set is necessary, not sufficient. Each phase also ends with a person using the result for its intended purpose.

### 9.2 Performance tolerances

Measured against the Phase 0 baseline on the same Mac, model file, engine build and settings.

| Measure | Tolerance |
|---|---|
| Decode tokens per second, one stream | Within 2% |
| Prefill tokens per second, 32K prompt | Within 2% |
| Cached time-to-first-token, loopback | No more than 5 ms slower |
| Aggregate decode at 4 concurrent | Within 2% |
| Gateway CPU at 4 concurrent | Lower than the Python server |

### 9.3 Scenario sets

Representative scenarios follow. The build agent expands each set to cover its phase's requirements.

**P1**
```gherkin
Scenario: A single user chats without Python
  Given splashd is serving Qwen4 and no Python process is running
  When a user sends a chat completion with streaming enabled
  Then tokens arrive as server-sent events ending with a done event
  And decode speed is within tolerance of the baseline

Scenario: The engine recovers from a crash
  Given a request is in flight
  When the engine process is killed
  Then the client receives an engine_recovering error
  And a new request succeeds once the engine has restarted

Scenario: A Rust host generates text with no HTTP listener
  Given a minimal Rust application that links splash-core in managed mode
  When it requests a streamed chat completion
  Then it receives typed content events ending with a completion event
  And no TCP port is listening in the host or the engine process
  And decode speed is within tolerance of the baseline

Scenario: Dropping a stream cancels generation
  Given a host is receiving a long generation through splash-core
  When the host drops the stream
  Then the engine stops generating and reports no active requests

Scenario: A managed engine does not outlive its host
  Given a host started the engine in managed mode
  When the host process exits without calling shutdown
  Then the engine process exits

Scenario: Two local applications share one engine
  Given an application has started splashd as a sidecar
  When a second application starts in managed mode on the same Mac
  Then it attaches to the running sidecar
  And only one engine process holds model weights

Scenario: A sidecar is local only
  Given splashd is running as a sidecar
  When another device on the network connects to its port
  Then the connection is refused
```

**P2a**
```gherkin
Scenario: Tool calls match the reference
  Given the reference transcript for a two-tool weather request
  When the same request is sent to splash-rs at temperature zero
  Then the rendered prompt matches the reference exactly
  And the tool calls match the reference in name and arguments

Scenario: Structured output is always valid
  When 50 requests with a JSON schema response format run 4 at a time
  Then every response validates against the schema

Scenario: An agent runtime completes a task over Chat Completions
  Given the Universal Agent Runtime has a provider entry for the RustySplash endpoint
  And an agent with two tools uses that provider
  When the agent is given a task that needs both tools
  Then the task completes without protocol errors
  And the run records usage reported by RustySplash
```

**P2b**
```gherkin
Scenario: A coding agent completes a task
  Given Claude Code is configured to use the splash-rs endpoint
  When it is asked to add a function and run the project's build
  Then the task completes without protocol errors
```

**P3**
```gherkin
Scenario: Clean install without Python
  Given a Mac with no Python installed
  When the user runs "splash models install" for Qwen4 and then "splash serve"
  Then the model and its draft download and verify
  And the server becomes ready

Scenario: The bundle contains no Python
  When the packaged application is inspected
  Then it contains no Python interpreter and no .py files
```

**P4**
```gherkin
Scenario: A heavy tenant cannot starve another
  Given tenant A is running its maximum concurrent long generations
  When tenant B sends a short request
  Then tenant B's time-to-first-token stays under the agreed bound

Scenario: Cached state is not shared between tenants
  Given tenant A has completed a request with a 20,000 token prompt
  When tenant B sends the identical prompt
  Then tenant B's usage reports zero cached tokens

Scenario: Stored responses are private
  Given tenant A created a stored response
  When tenant B requests it by ID
  Then the result is 404

Scenario: Over quota is an orderly refusal
  When a user exceeds their tokens-per-minute limit
  Then they receive 429 with a Retry-After header
  And other users are unaffected

Scenario: A client cannot raise its own priority
  Given a tenant with the normal priority class
  When its request asks for foreground priority
  Then the request runs at normal priority
```

**P5**
```gherkin
Scenario: Only the tailnet can reach the server
  Given splashd is bound to the tailnet
  When a device on the same LAN but not on the tailnet connects
  Then the connection is refused

Scenario: Identity comes from the tailnet
  When an allowed tailnet user sends a request with no API key
  Then the request is attributed to that user's tenant

Scenario: A dropped stream resumes
  Given a remote client is receiving a long generation
  When its connection drops for 10 seconds and it reconnects with its last event ID
  Then it receives the remaining tokens with none lost or repeated

Scenario: An abandoned stream is cleaned up
  Given a client disconnects and does not return within the grace period
  Then the generation is cancelled and its admission units are released

Scenario: A long job is collected later
  When a user submits a job and disconnects
  Then the result is available in that user's mailbox when they return
```

**P6 and P7**
```gherkin
Scenario: First run from the host console
  Given a fresh install on the inference Mac
  When the operator completes setup in the app
  Then the server is running, bound to the tailnet, with one admin user

Scenario: Adopting a new engine release
  Given a newer upstream engine tag
  When the documented upgrade procedure is followed
  Then all phase scenario sets pass and performance stays within tolerance
```

**P8 (conditional)**
```gherkin
Scenario: A single-binary host generates text
  Given a Rust application built with the inproc feature
  When it requests a streamed chat completion
  Then it receives typed content events ending with a completion event
  And no engine child process exists
  And decode speed is within tolerance of the baseline

Scenario: Switching tiers needs no host rewrite
  Given a host application that passes the managed-mode library scenarios
  When it is rebuilt with the inproc feature and the engine mode set to in-process
  Then the same scenarios pass with no other source changes
```

---

## 10. Risks and unknowns

| # | Risk or unknown | Effect | Response |
|---|---|---|---|
| R1 | The engine boundary is not what the documentation implies | D2 changes; Phase 1 grows | Phase 0 settles it before any build work; both paths sit behind one trait |
| R2 | Upstream docs read here predate Qwen4 | Flags, limits or internals differ | Treat the fork's source as the authority; Phase 0 verification list |
| R3 | Constraint compilation and output parsing are subtle | Tool calling regresses | Differential scenarios against reference transcripts; this is the Phase 2a focus |
| R4 | Tokenization or image preprocessing turns out to be Python-side and intricate | Phase 2a grows | Located in Phase 0; exact-match comparison on rendered prompts and counts |
| R5 | The frame protocol changes between upstream releases | Upgrades break | Version handshake in `splash-protocol`; upgrade scenario in P7 |
| R6 | Speculative decoding helps less under concurrency | Per-user speed at load is lower than single-stream numbers suggest | Measured in Phase 0 baseline at 1, 2, 4, 8; capacity guidance comes from that data |
| R7 | Tenant fairness is not expressible in the parking lot as it stands | Phase 4 needs crate work | Verify early; extend the crate rather than work around it |
| R8 | Tailnet identity lookup behaves differently with the Headscale fork or the chosen client variant | Identity falls back to keys | Verify in Phase 0; API keys and JWTs work regardless |
| R9 | Draft model licenses restrict serving to others | Cannot ship as planned | Checked in Phase 0 before any user is onboarded |
| R10 | One Mac's capacity is misjudged | Users wait | Capacity is stated from measured data only; see below |
| R11 | The engine cannot be exposed through a C ABI without changing upstream source | Tier 3 is blocked or raises upgrade cost | Tier 3 is gated on a Phase 0 finding; Tier 2 delivers embedding regardless |
| R12 | Several applications each start their own engine on one Mac | Memory contention, failed loads | Discovery record and attach-by-default (FR-LIB-9, FR-SIDE-3) |
| R13 | An in-process engine fault ends the host application | Lost host state | Stated trade-off of Tier 3; hosts that cannot accept it use Tier 2 |

### Capacity: what is known

There is no published measurement for Qwen4 on a 128 GB Mac. The reference points are:

- **[B]** M5 Ultra 96 GB, Splash, Qwen4 4-bit: about 347 tokens per second single-stream at short context; about 318 at 6-bit using 47 GB.
- **[B]** M5 Ultra 256 GB, one user report: 152 tokens per second single-stream and 484 total across 8 parallel requests, roughly 60 per user.
- **[U]** M5 Pro 48 GB, Qwen3.6-35B-A3B at Splash's launch: 210 tokens per second single-stream and 357 aggregate at 4 concurrent, roughly 89 per user.

The pattern is consistent: batching raises total throughput by less than the number of users, so each user's speed falls as concurrency rises. Planning numbers for the target Mac come from the Phase 0 baseline and nowhere else. Expect a handful of simultaneously active generations, not dozens. Many more people can be *enrolled*, because most are reading or typing at any moment.

---

## 11. Decisions from Travis

All eleven were decided on 2026-12-18. The record is `docs/decisions/0000-section-11-decisions.md`.

1. **Fork location and vendoring.** splash-rs and the Splash fork live under the `GQAdonis` GitHub account; vendor at `vendor/splash` as a git submodule pinned to a fork commit.
2. **Model file.** Qwen4-35B-A3B, MLX 6-bit, as the Phase 0 baseline; MLX 4-bit measured beside it.
3. **Identity source.** Tailnet identity plus gateway API keys first; flint-gate JWTs plug in later through the same identity type.
4. **Tenant model.** Tenant = organization with users inside; one tenant at first deployment.
5. **Per-session context cap.** 128K default, raised per user by policy; provisional until Phase 0 measures KV per token.
6. **`/v1/systemone` and `/v1/judgments`.** Both out of scope until a client needs one.
7. **Web chat page.** Upstream's page, unchanged, from Phase 2; the React client build replaces it in Phase 6.
8. **Product name.** RustySplash. Splash and Apache-2.0 credited in notices; binaries `rustysplash` and `rustysplashd`. Other names in this document (`splashd`, `splash` CLI) are working names until Phase 7 renames them.
9. **Behavior-test tooling.** The `GQAdonis/cucumber` and `GQAdonis/gherkin` forks, pinned to a commit.
10. **In-process library (Tier 3).** No consumer; Phase 8 stays parked.
11. **First library consumer.** The Tauri app's Rust core first. The first external consumer is PatientGPT through the Universal Agent Runtime, which connects to the OpenAI-compatible REST endpoint (Tier 1).

---

## 12. Instructions for the build agent

1. Read this document fully, then start at Phase 0. Do not write product code before the Phase 0 exit criteria are met.
2. The fork's source is the authority on how Splash behaves. Where it disagrees with this document, record the difference in `docs/discovery/verification.md` and follow the source.
3. Do not modify files under `vendor/splash` or its build process. If a change there seems necessary, stop and raise it.
4. Rust only for new code. No Python, including build scripts and tooling.
5. Verification is behavior scenarios at phase end. Do not add unit-test suites or intermediate test gates unless directed.
6. Stay inside the current phase. List optional improvements and follow-on ideas separately; do not build them.
7. Confirm current stable versions of Axum, Tokio, Tauri, React and Vite at initialization and record them in `docs/decisions/0001-toolchain.md`.
8. Report status using these words precisely: planned, implemented, reviewed, verified, deployed, blocked.
9. Never log prompt or completion content.
10. Raise the items in Section 11 with Travis rather than choosing silently.
11. Treat `splash-core` as a product surface from Phase 1. Server code calls the same public API a host application would; it does not reach around it.
12. Do not start Phase 8 unless its gate in Decision D8 is recorded as met and Travis has approved it.

---

## 13. Conclusion

Splash solved the hard problem: getting a frontier-class open model to run fast on a Mac. It solved it for one person at one desk. The work in this plan is everything between that desk and a team: knowing who is asking, sharing the GPU fairly, keeping each person's context private, surviving real networks, and running as a service that needs no second runtime.

The design does that by leaving the engine alone and rebuilding the layer around it in Rust, with the parking lot deciding who runs and the engine deciding how. The tailnet supplies the private path and the identity. The first step is Phase 0, which replaces this document's assumptions with facts from the fork and a baseline from the actual Mac. Everything after that is measured against it.

---

## Sources

Upstream Splash (stored copies; dates are when the copy was captured):

- Repository: https://github.com/incoai/splash (2026-12-04)
- Development guide: https://github.com/incoai/splash/blob/main/DEVELOPMENT.md (2026-09-19)
- Server reference: https://github.com/incoai/splash/blob/main/docs/server.md (2026-11-02)
- API reference: https://github.com/incoai/splash/blob/main/docs/api.md (2026-11-03)
- Models: https://github.com/incoai/splash/blob/main/docs/models.md (2026-10-30)
- Internals: https://github.com/incoai/splash/blob/main/docs/internals.md (2026-11-04)
- Performance: https://github.com/incoai/splash/blob/main/docs/performance.md (2026-10-02)
- Releases: https://github.com/incoai/splash/releases

Scheduler:

- https://github.com/Prometheus-AGS/prometheus-parking-lot-rs (README as of 2026-10-24, version 0.3.0)

Benchmarks and model references:

- Qwen4-35B-A3B on a Mac Studio M5 Ultra: https://libre-software.net/ai/qwen4-35b-a3b-mac-studio-m5-ultra/ (checked 2026-12-09)
- M5 user reports: https://llamaperf.com/mac/m5
- Unsloth Qwen4 guide: https://unsloth.ai/docs/models/qwen4

Not verified for this document: the contents of the local Splash fork, the current behavior of the Headscale fork, the parking lot's 0.3 API beyond its README, and the Tailscale client behaviors described in Section 6, which are stated from general knowledge and flagged for verification.
