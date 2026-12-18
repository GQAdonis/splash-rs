# 0000. Section 11 decisions

| | |
|---|---|
| **Date** | 2026-12-18 |
| **Decided by** | Travis James (accepted all recommendations as written) |
| **Status** | Accepted. All inputs from Travis received by 2026-12-18. |
| **Authorship** | Options and recommendations drafted by Claude (AI-assisted) from the plan and the uploaded Splash source; decision by Travis James. |
| **Full reasoning** | [Splash-RS: Section 11 decisions](https://claude.ai/artifact/6NtL9kiUCWTNmq5xowsYML) |

Numbers match Section 11 of `docs/splash-rs-architecture-spec-plan.md`. Number 0001 is reserved for the toolchain record (Section 12, instruction 7).

| # | Decision | What was decided | Still owed |
|---|---|---|---|
| 1 | Fork location and vendoring | splash-rs and the Splash fork live under the `GQAdonis` GitHub account. Vendor the fork at `vendor/splash` as a git submodule pinned to a fork commit. | None. |
| 2 | Model file | Qwen4-35B-A3B, MLX 6-bit, is the Phase 0 baseline. MLX 4-bit is measured beside it; the final pick follows the Phase 0 numbers. | Phase 0 confirms the exact Hugging Face repository names. |
| 3 | Identity source | Tailnet identity plus gateway-issued API keys for the first deployment. `splash-auth` uses one identity type so flint-gate JWTs plug in later; they are enabled when a Prometheus Fabric consumer needs them. | None. R8 (Headscale lookup) is still verified in Phase 0. |
| 4 | Tenant model | A tenant is an organization; users belong to a tenant. The first deployment has one tenant with per-user limits. The tenant key is in the schema and admin API from Phase 4; no cross-tenant management screens until a second tenant exists. | None. |
| 5 | Per-session context cap | 128K tokens per request by default, raised per user by policy up to the engine maximum (1,048,576 for Qwen4-35B-A3B). Provisional until Phase 0 measures KV memory per token. | None. |
| 6 | `/v1/systemone` and `/v1/judgments` | Both out of scope until a client needs one. `/v1/judgments` is removed from Phase 2. Both share upstream's scoring code, so adding them later is one unit of work. | None. |
| 7 | Web chat page | Serve upstream's chat page unchanged from the gateway from Phase 2, embedded as static files. Replace it in Phase 6 with the browser build of the Tauri app's React client. | None. |
| 8 | Product name | The product is **RustySplash**; "splash-rs" stays the repository and codename. Credit Splash and Apache-2.0 in the notices. The binaries are `rustysplash` (CLI) and `rustysplashd` (server), so they do not clash with upstream's `splash` command. | None. |
| 9 | Behavior-test tooling | Use the `GQAdonis/cucumber` and `GQAdonis/gherkin` forks, pinned to a commit. They are Travis's standard forks. | None. |
| 10 | In-process library (Tier 3) | No consumer named. Phase 8 stays parked. Revisit only if an application must ship as one binary, or Phase 0 shows the process hop is noticeable. | None. |
| 11 | First library consumer | The Tauri app's Rust core is the first consumer of `splash-core`. The first external consumer is PatientGPT, through the Universal Agent Runtime (UAR). UAR connects to RustySplash's OpenAI-compatible REST endpoint (Tier 1), not by linking `splash-core`, so the OpenAI-compatible API is what UAR depends on. | None. Checked 2026-12-18 in `docs/discovery/uar-integration.md`: UAR uses streaming Chat Completions and the model list only. |

## Follow-on decision, 2026-12-18: Phase 2 split

Travis chose to split Phase 2 into **2a, Chat Completions parity** (tools, constraints, reasoning, images, usage, errors, ingress limits) and **2b, remaining API surfaces** (Responses, Anthropic Messages, legacy completions, count-tokens, tokenize, apply-template, upstream chat page). The total scope is unchanged; the order puts UAR on RustySplash sooner. Recommendation drafted by Claude (AI-assisted) from UAR's source; decision by Travis James.

## Follow-on decision, 2026-12-18: engine source is the M1/M2 fork of Splash

Travis chose to vendor the Apple7/8 (M1/M2) variant of Splash instead of upstream `main`. This amends decision 1; the location (`GQAdonis/splash`, submodule at `vendor/splash`) is unchanged.

| | |
|---|---|
| **Why** | The target Mac is an Apple M1 Max (32 GPU cores, 64 GB, macOS 26.7.4). Upstream Splash refuses GPU families below 9 at startup (`runtime/metal/DeviceCapabilities.cpp`, `apple_gpu_family_9_required`), and its kernels are written for M3 and later. |
| **Source** | `paperniuk/splash`, branch `apple7-m1-1.8.2` (Apache-2.0), described in upstream issue incoai/splash#131. It adds Apple7/8 kernels and leaves the Apple9+ kernel policy alone. |
| **Pin** | Pushed to `GQAdonis/splash` as branch `m1-1.8.2`; `vendor/splash` is pinned to commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55` (16 commits past the `1.8.2-m1` release tag, 365 commits ahead of upstream 1.8.2). |
| **Protocol** | The engine protocol files (`runtime/engine/Protocol.hpp`, `Protocol.cpp`, `server/protocol.py`, `dev/tests/engine/protocol_golden.txt`) are identical between upstream 1.8.2 and the pinned commit. Both are `PROTOCOL_VERSION = 20`, `STATUS_SCHEMA_VERSION = 8`. |
| **Working checkout** | `/Volumes/T7/Projects/references/splash` holds the same fork with remotes `origin` (GQAdonis) and `m1` (paperniuk), for building and for bringing in later M1 releases. |

Still owed:

- The M1 path is not in upstream. Each engine upgrade now means taking a new `apple7-m1-*` branch from the M1 fork, not an upstream tag. If that fork stops, the choice is to stay on the last M1 release or move to an M3-or-newer Mac.
- Nothing has been built or run on the target Mac. Speed and stability figures for the M1 Max are the fork author's and other users' reports in issue #131, not measurements from this project.
- Users in issue #131 reported macOS aborting long GPU commands on a Mac in desktop use (`kIOGPUCommandBufferCallbackErrorImpactingInteractivity`). Check this in the Phase 0 baseline at 32K and 128K prompts.
- `docs/discovery/engine-protocol.md` and `docs/discovery/python-inventory.md` were written from an older source copy (protocol version 18). Redo them against the pinned commit.
- The Metal Toolchain is not installed on the target Mac (`xcodebuild -downloadComponent MetalToolchain`).

Options and evidence gathered by Claude (AI-assisted) from the Splash source and upstream issue #131; decision by Travis James.
