# Phase 2a acceptance on the isolated Mac

**B4 is blocked. All eight cases remain NOT_EXERCISED.** The [feasibility exercise](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/monitoring-feasibility/report.md) found zero independent denial events and no loss accounting. The repository supplies Rust collectors and receipt readers. The approved external OS observer and hard memory containment still need host evidence. Do not rehearse a case, change privileges, freeze a candidate or start a partial packet.

Before B4, confirm the [host capabilities](coverage.md) and approvals, reconcile outstanding effects and cumulative budget, and obtain Travis's separate authorization for one whole packet. Count all prior driver and worker calls, elapsed time and repairs against 2,100 calls and 2,880 minutes. An earlier feasibility result earns no acceptance credit.

## What each journey must prove

Use the [adopted matrix](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/adopted-contract.json) and [monitoring requirements](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/monitoring-requirements.md). The [runner](../../features/tests/p2a/packet.rs) requires binding 4, plan 1, contract digest `87ecfa1a9761c80d53e773e9edb15380c6e9f82e9eaf3c41b15c3ef4fc59dcc0`. Resolve current signed KBD status before B4. Stop on any mismatch. The eight scenarios, 45 controls and 23 commands remain unchanged.

| Tagged case | Requirement | Real entry and independent observation | False positive excluded | Controls |
|---|---|---|---|---:|
| [LIMIT-1](../../features/p2a/limit-1.feature) | [Chat transport](../../openspec/changes/p2a-chat-gateway/verification.md) | Raw loopback clients, admission ledger, counters and clocks | A retained charge disappears before the last consumer | 4 |
| [TOOL-1](../../features/p2a/tool-1.feature) | [Chat turns](../../openspec/changes/p2a-chat-semantics/verification.md) | Complete, streamed and replayed calls against frozen tokens, types and ordered IDs | A valid object reaches the wrong call | 5 |
| [SCHEMA-1](../../features/p2a/schema-1.feature) | [Generation](../../openspec/changes/p2a-constrained-generation/verification.md) | Fifty completions at width four, native frames, mask rows and active matcher timing | A client stop counts as natural completion | 12 |
| [THINK-1](../../features/p2a/think-1.feature) | [Chat turns](../../openspec/changes/p2a-chat-semantics/verification.md) | Both response modes and both flag axes against token boundaries | Reasoning escapes into tool arguments | 4 |
| [MEDIA-1](../../features/p2a/media-1.feature) | [Vision](../../openspec/changes/p2a-inline-media/verification.md) | Cold inline images and PDF, independent page and pixel references, worker and denial observations | A cached answer hides missing pixels or missing sandbox proof | 3 |
| [WIRE-1](../../features/p2a/wire-1.feature) | [Chat transport](../../openspec/changes/p2a-chat-gateway/verification.md) | Anonymous discovery, responses and worker loss against frames and usage | A terminal marker masks a stream failure | 7 |
| [HOST-1](../../features/p2a/host-1.feature) | [Host chat](../../openspec/changes/p2a-public-hosts/verification.md) | Managed and Attach, call ledger, frame identity and lifecycle | Typed failures, authority or media disappear on Attach | 6 |
| [AGENT-1](../../features/p2a/agent-1.feature) | [Agent outcome](../../openspec/changes/p2a-agent-acceptance/verification.md) | Isolated UAR and Liter, two refusals and two jobs against the weather ledger and engine totals | Correct facts with no weather execution | 4 |

## Host inputs

Only an authorized host may supply these values. Environment access alone cannot authenticate the operator. The host verifies signed KBD status, packet order, permissions, remaining budget, source cleanliness, approvals, memory, external identities, isolated client, local tools and effective configuration. Preserve the proofs outside the case directory and bind them by digest. Follow the [exact commands and stop rules](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/plan.md#one-boundary-packet). No extra flags or retries.

- Start at the workspace root with one writer. Use a fresh mode 0700 temporary root per case, a dedicated `CARGO_TARGET_DIR` **ending in `target`** and no inherited `RUSTYSPLASH_*` values. Run without privileges, with matching real and effective user and group IDs, all nonzero. Use canonical paths to regular executable files without set-ID bits. Keep other engines and test listeners off the host.
- Use the same packet build for the integration executable under `target/debug/deps`, the daemon, both sibling workers and the case helpers under `target/debug`. The PDF host and document worker must agree on RSP2. Keep the validation supervisor and child on the same executable.
- Use the Phase 1 read-only engine and model paths in [fixtures.rs](../../features/src/fixtures.rs). Each positive dispatch hashes the engine and both Metal files, verifies the installed model files including shards, and authenticates the processor beside the target config. Small Git blob IDs use read-only `/usr/bin/git hash-object --stdin` on an open file. Every reviewed fixture comes from the [manifest](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixture-manifest.json) and its index. A control uses the frozen observation with no model or service operation.
- Create `docs/discovery/evidence/phase-2a-chat-completions-parity/<run>/` and a fresh directory beneath it for each exact command ID. No symlinks. Set `SPLASH_P2A_RUN_ID` to this unique run name (1–96 ASCII letters, digits, underscores or hyphens), and `SPLASH_P2A_COMMAND_ID` to the matching packet ID such as `scn-limit-1`.
- Place a private JSON object at `<run>/limit-1.json` for LIMIT-1, similarly for each lowercased case. Use a mode 0400 regular file, single link, at most 16 KiB. Set `SPLASH_P2A_BINDING_SHA256` to the trusted SHA-256 of its exact bytes for both commands. Obtain that digest independently of the child.

| Field | Value |
|---|---|
| `run`, `case` | Run name and uppercase ID such as `LIMIT-1` |
| `binding_revision`, `adoption` | Integer `4` and `contract-adoption-phase-2a-chat-completions-parity-87ecfa1a` |
| `contract`, `contract_file` | Normalized digest above and raw SHA-256 of `adopted-contract.json` (`59b49fbb73039e11c30ef933d8be47f1e4ea632ab1c9bac0a2de74e0dc74c06a`). Match the candidate as JSON and the frozen snapshot after omitting `identity.contractDigest` and `identity.planRevision`. |
| `source`, `build` | SHA-256 of the host's source and build identity manifests covering all case invalidation keys, toolchain, dependency graph and features |
| `runtime`, `configuration` | SHA-256 of the verified host runtime and effective settings manifests including case-specific dependencies and profiles. Include client, tool catalog, renderer, fonts and timing assets where required |
| `lock`, `target` | Raw SHA-256 of Cargo.lock and the actual integration executable |
| `daemon`, `worker`, `validation_worker` | Raw SHA-256 of `rustysplashd`, `rustysplash-document-worker` and `rustysplash-validation-worker` |
| `engine`, `coverage_monitor`, `coverage_config`, `coverage_privileges` | SCHEMA-1, MEDIA-1, WIRE-1 and HOST-1 require digests of the pinned engine executable, approved observer executable, effective observer configuration and privilege record |
| `watchdog` | SCHEMA-1 requires the digest of `p2a-watchdog` |
| `sentinel`, `media_monitor` | MEDIA-1 requires the digest of `p2a-sentinel` and the same digest as `coverage_monitor` |

Use lowercase hex SHA-256. Keep credentials and private state out of these inputs. The runner checks local artifacts, hashes its own executable, assertion source, observer and feature, and records the paired binding digest. The host must independently establish the truth of its manifests. On a positive command leave `SPLASH_P2A_CONTROL` and `SPLASH_P2A_PARENT_SHA256` absent. The negative command supplies the adopted control selector. Set `SPLASH_P2A_PARENT_SHA256` only for that command to the independently verified SHA-256 of the immediately preceding successful `scn-…/receipt.json`. Keep both commands on the identical candidate.

## Reading a receipt

Keep the independent [coverage exchange](coverage.md) in the positive command directory. Require complete attribution, no lost events, observer disarm and cleanup. Missing proof is BLOCKED. A witnessed violation is FAIL even when other evidence is unavailable.

| Receipt fields | How to read them |
|---|---|
| `coverage`, `coverage_sha256` | Live monitoring record and digest. Coverage is null on controls and unmonitored commands. |
| `effects`, `effects_sha256` | Stage outcomes and digest. Inspect `prepare`, `scratch`, `arm`, `execution`, `removal`, `finish` and the `reconcile` flag. A null stage means it was never entered. Check `ok` and any `fault` on each attempted stage. |
| `replay` | Controls bind the positive command's `receipt_sha256`, `observation_sha256`, `coverage_sha256` and `effects_sha256`. They never arm observers or repeat live work. |

An exclusive `started.json` prevents reuse after interruption. An exclusive read-only `receipt.json` records identities, sanitized argv, timestamps, child status, counts, observations, comparisons and cleanup. The host preserves the actual process exits independently. A positive needs exit 0, one scenario and three successful steps. A negative needs child exit 101, two successful steps, exactly one deliberate final step failure and all named rejections. Each fresh mutation passes through the original comparator after a successful unmodified baseline. Missing active matcher evidence and a missing confinement attempt must classify as BLOCKED. Other required control predicates classify as FAIL. A Cargo failure alone proves nothing.

On any unexpected result or incomplete receipt stop immediately. Retain all previous attempts, mark unobserved work NOT_EXERCISED and reconcile any effects including listeners, credentials, orphan processes and temporary storage before any authorized resumption. SIGINT and SIGTERM during a case drain the collector through its shutdown path. Forced termination may leave an incomplete attempt and private scratch. The host owns final reconciliation, resource high-water marks, case verdicts and boundary-results.json. A control can show grader sensitivity even when the corresponding live activation was never available. Never accept it without the matching successful live receipt.

## Journey module interface

Each file in [tests/p2a](../../features/tests/p2a) named for the lowercased case without `-1` exports three functions to its parent module.

- `async fn collect(ctx: &Context) -> Result<Observation>` owns one bounded live journey including shutdown on every path. Use `ctx.scratch` and `ctx.fixtures.bytes("media/pages.pdf")?` or `ctx.fixtures.json("wire.json")?`. Return `Observation { attempted, observed, data }` with u64 counts and a nonempty JSON object. Include the effective configuration digest as a numeric array, high-water counts, safety observations and the original denominator. Only static lowercase keys with underscores and digits, numbers, flags, arrays, objects and null may be retained. Never encode payloads as numeric arrays or retain generated strings or content hashes.
- `fn compare(data: &Value, checks: &mut Checks) -> Result<()>` records each predicate via `checks.require(condition, "name")?` for failure or `checks.witness(condition, "name")?` for missing proof. Use the exact adopted rejection names even for passing baseline assertions. Include every other required assertion. No control-aware branching.
- `fn mutate(data: &mut Value, reason: &str) -> Result<()>` changes only the designated sanitized fields. Reject unknown reasons and unavailable mutation targets. The runner handles copying, baseline validation, rejection identity, classification and exit.

Use `live::with_daemon(ctx, Observer::new(), async |live| { … })` or `live::with_profile` for the configured service and `live::with_home` for the Managed home. Await the full scope. Time out individual operations inside it. Use `live.discovery`, `live.chat`, `live.open` and `live.observer.snapshot()` to correlate wire events with a request by ID. Reject ambiguous associations. Select extra mask, document or pattern observations through `Observer::configured`. All raw observations and home salts stay in memory. Error labels must be static, content-free `Fault::Fail` or `Fault::Blocked` values.

## Independent host observations

Before dispatch, identify the actual OS facilities, permissions, process attribution, clocks, loss accounting and cleanup owner for each requirement. An executable digest or an empty log alone cannot establish coverage. Use only approved facilities on owned processes and ephemeral resources. Keep privileges outside the product and runner.

- [SCHEMA-1](schema.md) requires enforced validation memory limits, independent child peaks and coverage of attempted egress, including DNS and denials.
- [MEDIA-1](media-inputs.md) requires both [PDF confinement and scoped faults](media-sandbox.md) and ten refusal windows. The media exchange uses the private `p2a-<pid>-<timestamp>` scratch directory. Preserve its sanitized evidence before removal.
- [HOST-1 and WIRE-1](host.md) require independent coverage of recipients and log sinks. The engine compares native errors privately in memory. Never retain message text or a digest of its contents.
- [AGENT-1](uar.md) requires isolation of both client and tool service.

Preserve original receipts. Changes to source, build, runtime, fixtures, configuration, observer or assertions invalidate every dependent case. Treat uncertain dependencies as stale. Stop at the first unexpected result. No rerun follows without separate B5 authorization for the affected cases and controls.
