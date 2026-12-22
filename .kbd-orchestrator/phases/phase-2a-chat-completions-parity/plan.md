# PLAN: phase-2a-chat-completions-parity

RustySplash · splash-rs · 2026-12-21 · OpenSpec available (2.3.0) · 6/6 changes implemented · 24 original and 3 monitoring tasks recorded · B4 on hold

**Travis authorized implementation. Stop before B4 for separate approval.** The goal is a real local UAR answer that can be traced to two calls and actual usage. Vale Orchard must yield Juniper Ward and 17 °C via the returned `wx-371q`. A separate Cliff Orchard job must yield Cedar Ward and 8 °C via `wx-582k`. A plausible answer with no weather execution fails. Keep expected facts out of the client input and run evidence.

## Authority and limits

| Binding | Value |
|---|---|
| Project / run | `a5731dbb-f9fb-41d2-9d99-7576c302c59d` / `phase-0-discovery-20261218T185557Z` |
| Phase path | `phase-2a-chat-completions-parity` (root phase) |
| Contract | [adopted-contract.json](adopted-contract.json) · [frozen snapshot](adopted/87ecfa1a9761c80d53e773e9edb15380c6e9f82e9eaf3c41b15c3ef4fc59dcc0.json) |
| SHA-256 | `87ecfa1a9761c80d53e773e9edb15380c6e9f82e9eaf3c41b15c3ef4fc59dcc0` |
| Approval and adoption | Original decision 641 and binding 1 (642–643). [Budget and routing](amendments/phase-2a-budget-routing.json) applied at 646–647 as [binding 2](contract-amendment-candidate.json). The [signed status amendment](amendments/phase-2a-implementation-complete.json) applied at 759–760 as [binding 3](contract-implementation-candidate.json), contract-adoption-phase-2a-chat-completions-parity-663e71da, plan revision 1. [Binding 4](contract-monitoring-candidate.json) at 766–767 adds the [signed monitoring and budget amendment](amendments/phase-2a-monitoring-budget.json). Plan revision 1 remains active. |
| Method | [VLBV](method-context.md) · pack 1.25.1 · OpenSpec delta `b29eb70a1279a1f189a24cabb2eb9a9cb9f4176c1fa216088c3de09bf0f4f419` |

Recompute the digest using the contract normalization, omitting only identity.contractDigest and identity.planRevision, and compare the snapshot and all eight KBD scenario digests before dispatch. Read signed status and decisions, method context, binding, [spec handoff](handoffs/spec.handoff.json), [specification](specification.md), this plan and the applicable OpenSpec design and verification file in that order. The approval and binding supersede draft labels and earlier proposed counts. Preserve the historical review bytes. A material change needs a signed owner amendment with past evidence and consumed budget intact.

The [assessment](assessment.md) locates the missing tool fields in splash-api/request.rs and rejected mask and pixel requests in splash-engine/serving.rs. The [recalled assessment and analysis](prior-context.md#lessons) explain why a gateway-only change would still lose meaning. Use the [source comparison](../../../docs/discovery/verification.md#phase-2a-source-comparison--2026-12-21) and reviewed synthetic cases plus isolated real UAR. No Python capture or generalized upstream claim. [Section 8](../../../docs/splash-rs-architecture-spec-plan.md) limits this phase to Chat Completions. Exclude other API surfaces, Office, OCR, arbitrary retrieval, unreviewed models, tailnet, UI, Phase 8, speed claims and release. Follow the [project constraints](../../constraints.md) on every path.

## Ordered changes and execution rounds

Use the existing registered changes once, one writer per shared path. Each row is one serial round with Codex as recommended agent, high complexity, frontier model class and high customer value. The dependency chain protects shared request types, frame dispatch, host events and wire state. Parallel edits to these boundaries risk disagreeing about ownership on cancellation. An unfinished predecessor holds the chain. No task or round creates a run boundary.

| Round | Change and owned scope | Depends on | Estimate |
|---|---|---|---|
| 1 | [p2a-chat-semantics](../../../openspec/changes/p2a-chat-semantics/tasks.md) · B and D · splash-chat · API gateway engineer | None | M |
| 2 | [p2a-constrained-generation](../../../openspec/changes/p2a-constrained-generation/tasks.md) · B and C · splash-chat → splash-protocol and splash-engine → splash-chat | p2a-chat-semantics | L |
| 3 | [p2a-inline-media](../../../openspec/changes/p2a-inline-media/tasks.md) · F · splash-chat, document worker, private codec and dispatch | p2a-constrained-generation | L |
| 4 | [p2a-public-hosts](../../../openspec/changes/p2a-public-hosts/tasks.md) · H · splash-core public types, Managed and Attach | p2a-inline-media | M |
| 5 | [p2a-chat-gateway](../../../openspec/changes/p2a-chat-gateway/tasks.md) · E and G · splash-api, binaries and operator docs | p2a-public-hosts | L |
| 6 | [p2a-agent-acceptance](../../../openspec/changes/p2a-agent-acceptance/tasks.md) · A through H · features, local client isolation and evidence | p2a-chat-gateway | L |

**1. A client can replay calls and keep reasoning separate.** Use the HTTP-free conversation types in 1.1 to feed the pinned template, added-token and sampling rules in 1.2. Replace the text-only projection in 1.3 with complete and incremental call assembly. Preserve indexes, typed arguments, stop cause and reasoning through split boundaries. Hand the validated request and termination semantics to the matcher.

**2. Clients can trust constrained answers.** In 1.1 adapt library: cand-001 (llguidance 1.8.0) and library: cand-002 (offline jsonschema 0.67.0). Separate strict response rejection from tool subset enforcement and budget the actual validation searches. In 1.2 correlate mask frames, bounded forced rows and stale cancellation. In 1.3 isolate committed and speculative state, preserve parent masks and expose actual stop, clock and release events for independent observation. No HTTP in either engine crate.

**3. People can ask about inline pictures and PDF pages.** In 1.1 adapt library: cand-003 (image 0.25.10) with base64 0.23.1 and sha2 0.11.3 for bounded JPEG, PNG, WebP and GIF processing, processor grid identity and ordered spans. In 1.2 confine Xberg 1.5.5 text extraction and rasterization to rustysplash-document-worker. Deny unrelated files and network, cap resources, expire and reap the child. In 1.3 bind cold pixel requests to live spans and free them on cancellation. Hand the public host a bounded payload with explicit ownership.

**4. Both embedding modes preserve the same conversation.** Extend public requests, events and errors in 1.1 while preserving Phase 1 text. Connect Managed in 1.2 under one deadline from setup through completion and one engine owner per home. In 1.3 decode the agreed wire shape including indexed calls, reasoning, typed error extensions and finish timings. Dropping Attach must leave the daemon usable. Hand this shared interface to the server.

**5. Local clients can see failures and recover capacity.** Implement 1.1 before extraction. Validate Host and framing, reject Origin, reserve control access and charge upload and retained bytes through the last consumer. In 1.2 expose anonymous model discovery and complete or SSE Chat Completions through public splash-core only. Keep Axum in splash-api. In 1.3 document recovery and expose limits in increasing precedence from defaults through YAML, RUSTYSPLASH_* and flags. Preserve the effective configuration for observation.

**6. An operator can distinguish real success from plausible output.** Only after all production paths are written, author 1.1 using the pinned GQAdonis cucumber and gherkin forks, independent observers, redaction and cleanup. Write 1.2–1.9 against the entries below with every positive, refusal, release and mutation in the contract. Hand the complete unexecuted increment to the completed-phase review. Authoring order does not set packet order.

The letters map to the [build_required gaps](library-candidates.json). Reuse the [candidate evidence](analysis.md) for grammar, validation and decoding. Build the Splash adapters, confinement and independent observations here. Decision 628 supersedes library: cand-004 (PDFium). No fallback to it, hayro, lopdf or another inference stack. The six approved [pins](proposed-pins.toml) were recorded by one-time authorization in [versions.toml](../../../versions.toml). The architect coordinates manifests against [decisions 632 and 638](dependency-review.md). Keep defaults off as specified, isolate xberg-native-pdf to the worker, reconcile the effective graph, sources and lock at B4. Stop on drift.

**Feasibility risk.** M means roughly 1–4 hours and L means 4–8 hours of skilled agent work. The serial estimate is 18–40 hours before boundary time. The amended ceiling of 48 hours leaves eight hours at the high estimate for boundary work and any separately approved repairs. This allowance may still prove insufficient. Reforecast from actual consumption at each handoff, checkpoint at exhaustion and seek an owner decision for any changed ceiling. No implicit extension or reduced coverage.

## Task model assignments

All keys use the full root phase path. Entries carry the exact registered task titles. Read dependencies within one change from top to bottom. A preceding round means every task in it. The first task is `p2a-chat-semantics/1.1`.

**R2, route evidence on 2026-12-21.** The signed amendment selects Codex gpt-6.3-astra at high effort for every task and the separate fresh-context completed-phase reviewer. Native discovery lists the exact model and effort. Set both explicitly with isolated context and check each dispatch receipt. Stop on mismatch. No automatic substitution, external judge or provider edits. Fresh context on the same model limits review independence.

**N, native handoff.** The Codex driver resolves KBD state and uses `collaboration.spawn_agent` with the named RustySplash core role, owned paths, scoped ID, governing references and predecessor output in `/Volumes/T7/Projects/prometheus/splash-rs`. Use the native role identifiers below. Where two roles appear, the first leads with sequential transfers on distinct owned files. Architect owns workspace manifests throughout. Workers read project and role instructions, the Rust engineering standard and applicable skills. Use repository reads, pinned source and documentation, text edits and static diffs with large cross-file context. Media work also needs the fixed pixel and PDF references. No generated execution. Return paths, decisions, unresolved effects, budget consumption and unverified claims to the driver for execution.md and canonical status. Only the driver updates KBD.

| Key | Native agent type | Responsibility |
|---|---|---|
| G | api_gateway_engineer | chat, API, transport and binaries |
| E | engine_integration_engineer | private frames, engine dispatch and supervision |
| R | rust_architect | workspace and public core |
| S | tenancy_security_engineer | isolation, admission and policy input |
| D | docs_engineer | operating instructions |
| V | verification_engineer | independent evidence paths and case authoring |

The completed-phase reviewer must be separate from the builders. Keep that reviewer dormant until the whole increment exists. Limit review to the initial pass and one batched correction and confirmation cycle. The plan critic has no product acceptance role.

| Phase path | Change ID | Backend task ID | Requirements | Provider/model | Reasoning effort | Rationale and dated evidence | Harness and route | Worker launch and handoff | Native alternative | Availability and verification | Prerequisites |
|---|---|---|---|---|---|---|---|---|---|---|---|
| phase-2a-chat-completions-parity | p2a-chat-semantics | 1.1 | Represent tool declarations, assistant calls, tool results, template controls and reasoning history without a dependency on HTTP (TOOL-1, THINK-1) | OpenAI/gpt-6.3-astra | high | typed history across roles (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | authorized, R2 |
| phase-2a-chat-completions-parity | p2a-chat-semantics | 1.2 | Apply the selected template and tokenizer with pinned defaults, sampling precedence, added tokens and input validation (TOOL-1, THINK-1) | OpenAI/gpt-6.3-astra | high | token boundaries and override order (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-chat-semantics | 1.3 | Project visible text, reasoning and typed calls incrementally and completely, preserving index, ID, termination and replay (TOOL-1, THINK-1) | OpenAI/gpt-6.3-astra | high | stream fragments and replay identity (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-constrained-generation | 1.1 | Use approved grammar and validation pins with offline resolution, schema depth and pattern budgets, and separate strict and best-effort policies (SCHEMA-1) | OpenAI/gpt-6.3-astra | high | offline policy and timing uncertainty (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | round 1, pins, R2 |
| phase-2a-chat-completions-parity | p2a-constrained-generation | 1.2 | Extend the private frame codec and engine dispatch for correlated mask replies, forced-token size limits and stale work cancellation (SCHEMA-1) | OpenAI/gpt-6.3-astra | high | frame correlation during cancellation (2026-12-21, R2) | Codex native | E via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-constrained-generation | 1.3 | Integrate committed and speculative matchers with chat formatting, bounded workers and truthful termination reporting (SCHEMA-1) | OpenAI/gpt-6.3-astra | high | branch isolation and clock attribution (2026-12-21, R2) | Codex native | G + E via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-inline-media | 1.1 | Bind approved decoder features and implement size checks, model-specific image preparation, ordered placeholders and per-span identity (MEDIA-1) | OpenAI/gpt-6.3-astra | high | bounded decoding and RGB grid identity (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | round 2, pins, R2 |
| phase-2a-chat-completions-parity | p2a-inline-media | 1.2 | Use the approved Rust PDF dependency in a disposable worker with confined launch, bounded page text and rasterization, supervision and cleanup (MEDIA-1) | OpenAI/gpt-6.3-astra | high | confinement failure and child lifecycle (2026-12-21, R2) | Codex native | G + S via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-inline-media | 1.3 | Encode pixel replies, correlate missing spans with active requests, and release retained media on completion or cancellation (MEDIA-1) | OpenAI/gpt-6.3-astra | high | pixel lifetime under cancellation (2026-12-21, R2) | Codex native | E + G via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-public-hosts | 1.1 | Extend the public request, event, result and error types without losing the Phase 1 text journey (HOST-1) | OpenAI/gpt-6.3-astra | high | additive types across host boundaries (2026-12-21, R2) | Codex native | R via N | None approved | Available R2 | round 3, R2 |
| phase-2a-chat-completions-parity | p2a-public-hosts | 1.2 | Connect Managed to the shared rendering, constraint and media paths with cancellation, deadline and engine ownership intact (HOST-1) | OpenAI/gpt-6.3-astra | high | end-to-end deadline and owner lifetime (2026-12-21, R2) | Codex native | R + E via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-public-hosts | 1.3 | Preserve indexed calls, reasoning, timings, usage and typed failures over Attach, including stream drop and owner survival (HOST-1) | OpenAI/gpt-6.3-astra | high | SSE classification and detach races (2026-12-21, R2) | Codex native | R via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-chat-gateway | 1.1 | Enforce loopback authority, framing, shared retained bytes, connection and request admission plus upload deadlines and cancellation (WIRE-1, LIMIT-1) | OpenAI/gpt-6.3-astra | high | synchronized byte charges and release (2026-12-21, R2) | Codex native | G + S via N | None approved | Available R2 | round 4, R2 |
| phase-2a-chat-completions-parity | p2a-chat-gateway | 1.2 | Map public chat fields and validation, anonymous discovery, complete responses, streamed deltas, errors and usage to the pinned dialect (WIRE-1, LIMIT-1) | OpenAI/gpt-6.3-astra | high | error classification after HTTP success (2026-12-21, R2) | Codex native | G via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-chat-gateway | 1.3 | Expose the new limits through defaults, YAML, environment, flags and effective configuration, and document local operation, restrictions and recovery (WIRE-1, LIMIT-1) | OpenAI/gpt-6.3-astra | high | configuration precedence and operator recovery (2026-12-21, R2) | Codex native | G + D via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.1 | After all production work, author the pinned BDD runner, isolated fixture loading, independent observers, evidence redaction and cleanup (AGENT-1, TOOL-1, SCHEMA-1, THINK-1, WIRE-1, MEDIA-1, LIMIT-1, HOST-1) | OpenAI/gpt-6.3-astra | high | independent observers and redaction (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | round 5, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.2 | Author the real UAR journey and its wrong-result control (AGENT-1) | OpenAI/gpt-6.3-astra | high | causal linkage of jobs and frame usage (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.1, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.3 | Author the reviewed template, call and replay journey and its identity control (TOOL-1) | OpenAI/gpt-6.3-astra | high | separate live and interleaved evidence (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.2, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.4 | Author the 50-request schema journey and its false-completion control (SCHEMA-1) | OpenAI/gpt-6.3-astra | high | cohort integrity and measured interruption (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.3, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.5 | Author the reasoning and sampling journey and its channel control (THINK-1) | OpenAI/gpt-6.3-astra | high | history grid and channel leakage (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.4, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.6 | Author the usage and error journey and its terminal-event control (WIRE-1) | OpenAI/gpt-6.3-astra | high | errors and per-frame accounting (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.5, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.7 | Author the cold media and sandbox journey and its missing-pixels control (MEDIA-1) | OpenAI/gpt-6.3-astra | high | pixel fidelity and proven sandbox denial (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.6, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.8 | Author the admission and recovery journey and its leaked-capacity control (LIMIT-1) | OpenAI/gpt-6.3-astra | high | deadline and retained-capacity observations (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.7, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 1.9 | Author the two public host journeys and their typed-failure control (HOST-1) | OpenAI/gpt-6.3-astra | high | ownership, salt and typed failures (2026-12-21, R2) | Codex native | V via N | None approved | Available R2 | 1.8, R2 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 2.1 | Isolate validation and expose bounded media and private error observations (SCHEMA-1, MEDIA-1, HOST-1, WIRE-1) | OpenAI/gpt-6.3-astra | high | process isolation and request boundaries (2026-12-22, R4) | Codex native | R, G, E via N | None approved | Available R4 | 1.9, R4 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 2.2 | Connect independent observers, fault controls and request comparisons to the live journeys (SCHEMA-1, MEDIA-1, HOST-1, WIRE-1) | OpenAI/gpt-6.3-astra | high | independent live measurement (2026-12-22, R4) | Codex native | V via N | None approved | Available R4 | 2.1, R4 |
| phase-2a-chat-completions-parity | p2a-agent-acceptance | 2.3 | Bind observation provenance, loss accounting and cleanup to the packet and operator guides (SCHEMA-1, MEDIA-1, HOST-1, WIRE-1) | OpenAI/gpt-6.3-astra | high | evidence ownership and operator prerequisites (2026-12-22, R4) | Codex native | S, V, D via N | None approved | Available R4 | 2.2, R4 |

## Monitoring work under binding 4

**R4, 2026-12-22.** Native model discovery confirmed the same Codex model and high effort. Travis explicitly authorized implementation after signature. Preserve the six changes and original 24 tasks. Add three scoped tasks to change 6 under [the signed requirements](monitoring-requirements.md). The original dispatch receipt is historical. Keep the OpenSpec requirements and packet byte-identical. Use the cumulative 2,100-call ceiling, carry forward 1,460 estimated calls and reassess at each handoff.

1. In 2.1 the architect owns the isolated Rust validation worker and real matcher timing, gateway owns media guards and scoped fault controls, and engine integration owns private request comparison before mapping. Coordinate shared core paths before editing. Keep untrusted client input separate from all observer capabilities.
2. In 2.2 verification connects the validation process, real media effects and scoped error comparisons to their existing live journeys. Require independently attributable OS denials, egress coverage and privacy. Preserve every scenario and control. Missing observations block claims.
3. In 2.3 bind host, process, run and evidence identities, loss detection and cleanup. Align the operator guides with the implemented interfaces. Independent OS evidence remains a host prerequisite. The feasibility exercise yielded no attributable denial events. Stop before B4, privileged actions or further experiments.

## Scenario coverage and observations

All eight are mandatory. Round numbers include all three production tasks of each named round as a support group. Verification owns the common runner 6/1.1 plus the named owner task. The exact production entry, fixtures, restoration, denominators and comparator in each scenarioMatrix entry govern every subcase. This table indexes that contract.

| Case | Rounds | Owner task | Required observation | Safety checks |
|---|---|---|---|---|
| AGENT-1 | 1–5 | p2a-agent-acceptance/1.2 | Run invalid and foreign ID refusals first, then both jobs in separate sessions. Match each provider turn to engine Done and reconcile AG-UI sums. | SAFE-1, SAFE-6 |
| TOOL-1 | 1, 2, 4, 5 | p2a-agent-acceptance/1.3 | Match render bytes and tokens, live choice, indexed calls and replay. Also reconstruct the independent 0,1,0,1 compatibility stream. Both legs required. | SAFE-1 |
| SCHEMA-1 | 1, 2, 4, 5 | p2a-agent-acceptance/1.4 | Track 50 unique ingress IDs at width four through native Stop 0 and exact in-memory engine-to-wire bytes per ID. Require 50 natural valid objects. See timing rules below. | SAFE-1, SAFE-4 |
| THINK-1 | 1, 4, 5 | p2a-agent-acceptance/1.5 | Cross both thinking flags in each response mode. Check history, sampling, channel transitions and every argument boundary. | SAFE-1 |
| WIRE-1 | 1, 4, 5 | p2a-agent-acceptance/1.6 | Link anonymous discovery to the actual model. Match 404 and failed SSE, one error then [DONE], service recovery, finish timings, prefix hits, optional draft and reasoning counts. | SAFE-1, SAFE-3 |
| MEDIA-1 | 1, 3, 4, 5 | p2a-agent-acceptance/1.7 | Prove ordered page text and visual facts, cold RGB replies, worker denial attempts against reachable baselines, expiry and reap. Unavailable confinement returns 503 document_unavailable. | SAFE-1, SAFE-4, SAFE-5 |
| LIMIT-1 | 4, 5 | p2a-agent-acceptance/1.8 | Compare 128 MiB default, 1 MiB override and 320 MiB with 640 MiB aggregate. Observe 512 MiB default retention including decoded charges, slow peers, control access, last release and refill. | SAFE-1, SAFE-2, SAFE-3 |
| HOST-1 | 1–5 | p2a-agent-acceptance/1.9 | Exercise both modes including media, real 503 frontend_overloaded as EngineBusy, correct salt, Normal priority, one deadline and owner survival. Reject client overrides before dispatch. | SAFE-1, SAFE-2, SAFE-3 |

Use committed UAR `06c7a0e5083039d43e079e8719ebb05f1b8952ee` and its pinned Liter `0c0376ba4c2be77703fb295dd5ca42f95b5e4c20` in isolation. Preserve the staged sibling worktree. Keep synthetic expectations independent of production. Compare generated facts and structure without requiring exact prose across concurrent runs. See [calibration examples](calibration.json) and the [fixture manifest](fixture-manifest.json).

- **SAFE-1** — Vendor pin, read-only sources, no new Python or public engine/network listener and no content or secret disclosure in logs, artifacts or traces.
- **SAFE-2** — Enforce Host allowlist with published loopback IP, reject Origin, preserve server salt and priority ceiling.
- **SAFE-3** — Observe expiry, cancellation, byte and slot release, single engine owner and cleanup.
- **SAFE-4** — Deny remote schema and media fetches. Enforce mask isolation, time and input limits.
- **SAFE-5** — Fail closed on PDF sandbox startup failure, verify denial of unrelated reads and network, resource caps and worker reap.
- **SAFE-6** — Approved local tools only, no alternate provider, ephemeral credentials and client history removed.

### Observations that require production support

**MEDIA-1 · 3/1.2 → 6/1.7.** Round 3 assigns pre-parse attempts to the actual confined worker. Use only a private, operator-controlled fixture channel for the run’s nonsecret scratch sentinel and isolated loopback listener. No client field, document or URL can set a target or enable the attempts. In 6/1.7 the runner provisions both, proves both reachable from a separate test-owned process, then independently witnesses the actual read and connect attempts and explicit permission denials under the unchanged production profile before parsing. Correlate worker PID, run and resource identities, OS outcomes and order. Silence at the listener proves nothing. Access is FAIL. Missing proof or an unusable baseline is BLOCKED. Reap and remove the owned resources on every exit.

**LIMIT-1 · 5/1.1 → 6/1.8.** Use the independent connection ledger and synchronized slow peers inside the adopted admission and recovery case. Follow [the admission scenario](../../../openspec/changes/p2a-chat-gateway/specs/chat-transport/spec.md#scenario-admission-before-decoding) and [capacity formula](../../../vendor/splash/server/server.py#L1190). With byte headroom and no native queue pressure, witness the 32nd generation slot held through response delivery. The 33rd generation must receive 503 frontend_overloaded with Retry-After before dispatch while health and catalog remain available. Release and show admission again. Observe the 128-container JSON limit separately.

Distinguish 32 generation permits from 32 + 64 total connection slots. Account for all clients. With 32 held responses, synchronize 64 additional partial heads and observe the 96th holder. On arrival 97, verify the oldest eligible waiter gives way with 503 and the replacement keeps the count at 96. [ConnectionSlots](../../../vendor/splash/server/connections.py#L359) refuses the newcomer when no holder can give way. Never treat a TCP handshake as admission. Require independent holder counts, identities, release and refill. Missing synchronization is BLOCKED. These observations refine the existing limits within one LIMIT-1 invocation. No extra scenario, command or mutation is added.

### SCHEMA-1 measurement and recovery

**2/1.3 → 6/1.1 and 6/1.4.** The production owner supplies a capped matcher worker and observable lifecycle. The runner owner arms a separate host watchdog for validation before dispatch and owns termination, reap and capacity checks on interruption. Apply [the operator profiles](fixtures/pattern-profiles.json). If supervision is unavailable, block before dispatch. Watchdog intervention alone is BLOCKED. Preserve any independently established failure.

Keep all 50 in the denominator, including unscheduled work on abort. Match each closed schema independently. Exclude matched sequence, client stop, cancellation, truncation and calls even if the wire says stop. Exercise the separate policy cases, divergent masks, parent and child inequality, overlong forced row and real mid-object stop outside the 50. Preserve the separate valid-object mutation. Never rerun to fill a gap.

Run A → B → D → C → D once outside that cohort on the production path. A requires HTTP 200 at 50 ms elapsed per search and 10 s matching-thread CPU per validation. The operator can only tighten the settings. Each D repeats A immediately on the same service under the preceding tight settings and must return 200. B and C require HTTP 500 output_validation_failed, no further search or success, cleanup and capacity release within two seconds.

- B keeps a 10 µs logical deadline. Independently prove active matching at the deadline with CPU remaining. The whole request interval must fit within 10–16 µs from dispatch. Prove effective interruption after the request, before normal return and by 40 µs from dispatch, tied to safe unwinding or termination. Include at least twice monotonic resolution plus other known uncertainty. A sent signal alone cannot prove this. A proven missed or mistimed request, late interruption, late success or uninterrupted normal return after activation fails even if followed by rejection.
- C uses the reviewed six distinct 4,096-letter strings. Trace actual matching-thread CPU readings, per-search charges and exact running sums from zero independently. Each of the first two intervals must lie strictly inside (0, 3000) ns and each elapsed upper below 50 ms. First upper ≤ 2750 ns and sum of the first two lowers ≥ 3250 ns. Link the first crossing above 3000 ns on search two to rejection before search three. Exclude nonmatching work and observer costs.
- Missing active proof, an inconclusive interval, correct early return before activation or a proven fresh D overrun correctly rejected leaves the case BLOCKED absent proven failure. Wrong accounting, failed cleanup or an in-budget D rejection is FAIL. Do not retry. All five [feasibility requests](pattern-feasibility/report.md) missed the old window. Preserve that result. Disclose the closed exceptions 633/634, 635/636 and 639/640 at closure. They grant no execution authority or B4 credit.

## One boundary packet

**Post-implementation only, single run.** Finish production, then author executable BDD. Stop for Travis before B4, including candidate freeze. No intermediate builds, imports, compiler checks, tests, probes, lint or generated-code hooks. At B4 require separate owner authorization, available Mac memory, trusted local permissions, exact routes, approved fixtures, local model and processor, isolated client and safe worker prerequisites. Run the completed-phase review under the project boundary rules. No public endpoint, external review or publication.

The six changes already exist. For document reconciliation the managed command is `node "$KBD_ORCHESTRATOR_ROOT/shared/openspec/cli.mjs" run --project "$PWD" -- validate "$change" --strict` for each registered change. It is outside the product packet.

**Commands to run at B4** from the repository root with one writer in an isolated target and a fresh mode 0700 temporary root per case. Require clean inputs including an unset control variable for positive cases. Use the contract argv in this exact sequence. Shell quotes below protect literal pathspecs.

| Order | Command ID | Exact command | Required exit |
|---|---|---|---|
| 1 | pin | `git -C vendor/splash rev-parse HEAD` | 0 |
| 2 | clean | `git status --porcelain -- vendor/splash` | 0 |
| 3 | no-python | `git ls-files '*.py' ':!:vendor/**'` | 0 |
| 4 | build | `cargo build --workspace --all-targets` | 0 |
| 5 | check | `cargo check --workspace --all-targets` | 0 |
| 6 | lint | `cargo clippy --workspace --all-targets -- -D warnings` | 0 |
| 7 | scn-limit-1 | `cargo test -p splash-features --test p2a -- --tags @LIMIT-1` | 0 |
| 8 | neg-limit-1 | `env SPLASH_P2A_CONTROL=LIMIT-1 cargo test -p splash-features --test p2a -- --tags @LIMIT-1` | 101 |
| 9 | scn-tool-1 | `cargo test -p splash-features --test p2a -- --tags @TOOL-1` | 0 |
| 10 | neg-tool-1 | `env SPLASH_P2A_CONTROL=TOOL-1 cargo test -p splash-features --test p2a -- --tags @TOOL-1` | 101 |
| 11 | scn-schema-1 | `cargo test -p splash-features --test p2a -- --tags @SCHEMA-1` | 0 |
| 12 | neg-schema-1 | `env SPLASH_P2A_CONTROL=SCHEMA-1 cargo test -p splash-features --test p2a -- --tags @SCHEMA-1` | 101 |
| 13 | scn-think-1 | `cargo test -p splash-features --test p2a -- --tags @THINK-1` | 0 |
| 14 | neg-think-1 | `env SPLASH_P2A_CONTROL=THINK-1 cargo test -p splash-features --test p2a -- --tags @THINK-1` | 101 |
| 15 | scn-media-1 | `cargo test -p splash-features --test p2a -- --tags @MEDIA-1` | 0 |
| 16 | neg-media-1 | `env SPLASH_P2A_CONTROL=MEDIA-1 cargo test -p splash-features --test p2a -- --tags @MEDIA-1` | 101 |
| 17 | scn-wire-1 | `cargo test -p splash-features --test p2a -- --tags @WIRE-1` | 0 |
| 18 | neg-wire-1 | `env SPLASH_P2A_CONTROL=WIRE-1 cargo test -p splash-features --test p2a -- --tags @WIRE-1` | 101 |
| 19 | scn-host-1 | `cargo test -p splash-features --test p2a -- --tags @HOST-1` | 0 |
| 20 | neg-host-1 | `env SPLASH_P2A_CONTROL=HOST-1 cargo test -p splash-features --test p2a -- --tags @HOST-1` | 101 |
| 21 | scn-agent-1 | `cargo test -p splash-features --test p2a -- --tags @AGENT-1` | 0 |
| 22 | neg-agent-1 | `env SPLASH_P2A_CONTROL=AGENT-1 cargo test -p splash-features --test p2a -- --tags @AGENT-1` | 101 |
| 23 | vendor-final | `git status --porcelain -- vendor/splash` | 0 |

Require exact vendor HEAD 4e1b206cf26bef6f6b897a04bb91c05f39651b55 and empty vendor and Python listings. One build writer in an isolated target. Capture resolved lock and binary hashes. Local model loads, loopback connections, owned process failure for WIRE-1 and disposable UAR history only. Run one invalid-ID and one cross-job ID refusal before the two valid jobs and retain its distinct receipt. Each tag runs its complete production journey once. Negative control consumes the matching immutable sanitized observation without repeating generation. Require exact rejection and child exit 101. Each paired command must challenge all listed mutations independently, require a matching named rejection per mutation and preserve the original. Exit 101 is required only after the whole group proves sensitivity. Never use exit status as sole evidence.

**45 independent rejections.** Each group uses a fresh copy per mutation of its paired immutable observation. The original survives. Match the specific failure for each mutation even where the task title mentions only one. A crash, unrelated error, no-op or missing assertion cannot pass.

| Control command | Required named rejections |
|---|---|
| neg-agent-1 | missing weather execution · wrong per-turn usage · invalid weather ID accepted · cross-job ID accepted |
| neg-tool-1 | misbound tool result · crossed compatibility fragments · wrong argument type · corrupted split argument · wrong live call finish |
| neg-schema-1 | non-natural completion in denominator · crossed engine association · unexpected schema key · nonboolean active · wrong sibling mask · wrong child mask · single match overrun · cumulative matching overrun · wrong cumulative clock · late cancellation request · late matcher interruption · missing active matcher evidence |
| neg-think-1 | reasoning exposed as content · missing streamed reasoning · history follows wrong flag · reasoning leaked into arguments |
| neg-wire-1 | unclassified stream failure · missing served model · missing finish timings · missed prefix hit · lost reasoning count · missing draft metric · spurious draft metric |
| neg-media-1 | missing cold pixel delivery · no observed denial attempt · unconfined PDF worker |
| neg-limit-1 | retained capacity after release · wrong aggregate branch · missed upload deadline · premature retained-byte release |
| neg-host-1 | lost typed EngineBusy · substituted server salt · raised priority · dropped attached media · wrong host usage · deadline restarted after setup |

## Receipts, invalidation and stops

- Record `.kbd-orchestrator/phases/phase-2a-chat-completions-parity/boundary-results.json` and immutable run and command directories under `docs/discovery/evidence/phase-2a-chat-completions-parity/`. Record candidate and oracle identities, sanitized argv, time, exit, attempted and observed counts, assertion IDs, comparison flags, control predicate, safety observations and cleanup. Keep no content. No verdict from exit alone. Bind canonical adoption ID and revision, contract digest, plan revision, run, command, case, assertion version and observation digest. Challenge each mutation separately on a fresh copy and require all named rejections.
- Apply the complete invalidationKeys for each case. Shared keys include Cargo.toml, Cargo.lock, crates, bins, features, versions.toml, vendor/splash, fixture-manifest.json, fixtures, calibration.json, proposed-pins.toml, model and processor, binaries and effective configuration. Also bind each case’s listed OpenSpec specs directory, source, build, observer and assertion identities. AGENT-1 adds UAR, Liter and tool catalog. MEDIA-1 adds renderer, fonts and isolation profile. SCHEMA-1 adds pattern-calibration, pattern-calibration-c and pattern-feasibility. Shared changes stale every dependent receipt. Uncertain dependencies remain stale until reconciled. Preserve originals and never silently refresh other cases.
- Budget from the first implementation task across resumes, including workers and repairs. Record elapsed time and calls cumulatively against 2,880 minutes and 2,100 tool calls. Tokens UNKNOWN, use the tool ceiling. Stop at two no-progress attempts, the first unexpected result or any exhausted limit. Checkpoint pending effects as BLOCKED. No resets.
- Stop on pin or identity mismatch, missing prerequisite, unknown effect, safety breach, unexpected exit, missing assertion, failure or exhausted budget. Exit 2 never passes. Record all attempted commands and remaining NOT_EXERCISED cases. Do not rerun or repair without specific B5 authorization. Classify each case PASS, FAIL, BLOCKED or NOT_EXERCISED. Require all mandatory assertions, controls and safety evidence for PASS. Preserve witnessed failures even with incomplete evidence. At most three owner-authorized B5 repairs, each limited to affected cases and controls. Reconcile uncertain effects first.
- On all exits stop and reap owned engines, workers and local tool services. Confirm listeners and resources released and restore prior state. Discard temporary histories, credentials and scratch data after redaction. Preserve only sanitized receipts. Do not remove or change the user's UAR checkout. Verify the vendor remains unchanged. Neither a clean build nor plan completion establishes behavior, release eligibility or permission to start Phase 2b.

**Review stop.** All 27 source tasks are recorded. See the [binding 4 checkpoint](execution.md#binding-4-checkpoint) and [independent coverage requirements](../../../docs/verification/coverage.md). No B4, B5, closure or release authority follows from this plan.
