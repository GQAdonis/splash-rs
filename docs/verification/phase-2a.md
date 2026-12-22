# Phase 2a acceptance on the isolated Mac

A plausible final answer can conceal a skipped weather tool, a crossed call or an incorrect usage total. The operator needs independent evidence for the same turns. These cases are **planned**, with verdict **NOT_EXERCISED**. This guide gives no execution authority.

## What each journey must prove

Use the [adopted matrix](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/adopted-contract.json) for every assertion, independent reference, variant and negative predicate. The original implementation binding is revision 2, plan 1, digest `474b8271a5223365cd0b8624fe1e129f1c5f59812dd6971ab42ccc2dba4f82fe`. Resolve the latest signed binding before B4. The compiled reference freezes the scenario matrix and packet commands across changes to completion status.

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

- Start at the workspace root with one writer. Use a fresh private temporary root, a dedicated `CARGO_TARGET_DIR` **ending in `target`** and no inherited `RUSTYSPLASH_*` values. Cargo puts the integration binary in `target/debug/deps`. The PDF supervisor resolves the sibling worker from `target/debug`. The daemon and worker must both come from the packet build. No competing local engine or test listener.
- Use the Phase 1 read-only engine and model paths in [fixtures.rs](../../features/src/fixtures.rs). Each positive dispatch hashes the engine and both Metal files, verifies the installed model files including shards, and authenticates the processor beside the target config. Small Git blob IDs use read-only `/usr/bin/git hash-object --stdin` on an open file. Every reviewed fixture comes from the [manifest](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixture-manifest.json) and its index. A control uses the frozen observation with no model or service operation.
- Create `docs/discovery/evidence/phase-2a-chat-completions-parity/<run>/` and a fresh directory beneath it for each exact command ID. No symlinks. Set `SPLASH_P2A_RUN_ID` to this unique run name (1–96 ASCII letters, digits, underscores or hyphens), and `SPLASH_P2A_COMMAND_ID` to the matching packet ID such as `scn-limit-1`.
- Place a private, immutable JSON object at `<run>/limit-1.json` for LIMIT-1, similarly for each lowercased case. Set `SPLASH_P2A_BINDING_SHA256` to the trusted SHA-256 of its exact bytes for both commands. Obtain that digest independently of the child. Use these fields.

| Field | Value |
|---|---|
| `run`, `case` | Run name and uppercase ID such as `LIMIT-1` |
| `binding_revision`, `adoption` | Current integer revision and signed adoption decision ID |
| `contract`, `contract_file` | Adopted normalized contract digest and SHA-256 of the actual adopted-contract.json file |
| `source`, `build` | SHA-256 of the host's source and build identity manifests covering all case invalidation keys, toolchain, dependency graph and features |
| `runtime`, `configuration` | SHA-256 of the verified host runtime and effective settings manifests including case-specific dependencies and profiles. Include client, tool catalog, renderer, fonts and timing assets where required |
| `lock`, `daemon`, `worker` | Raw SHA-256 for Cargo.lock, debug/rustysplashd and debug/rustysplash-document-worker |

Use lowercase hex SHA-256. Keep credentials and private state out of these inputs. The runner checks local artifacts, hashes its own executable, assertion source, observer and feature, and records the paired binding digest. The host must independently establish the truth of its manifests. On a positive command leave `SPLASH_P2A_CONTROL` and `SPLASH_P2A_PARENT_SHA256` absent. The negative command supplies the adopted control selector. Set `SPLASH_P2A_PARENT_SHA256` only for that command to the independently verified SHA-256 of the immediately preceding successful `scn-…/receipt.json`. Keep both commands on the identical candidate.

## Reading a receipt

An exclusive `started.json` prevents reuse after interruption. An exclusive read-only `receipt.json` records identities, sanitized argv, timestamps, child status, counts, observations, comparisons and cleanup. The host preserves the actual process exits independently. A positive needs exit 0, one scenario and three successful steps. A negative needs child exit 101, two successful steps, exactly one deliberate final step failure and all named rejections. Each fresh mutation passes through the original comparator after a successful unmodified baseline. Missing active matcher evidence and a missing confinement attempt must classify as BLOCKED. Other required control predicates classify as FAIL. A Cargo failure alone proves nothing.

On any unexpected result or incomplete receipt stop immediately. Retain all previous attempts, mark unobserved work NOT_EXERCISED and reconcile any effects including listeners, credentials, orphan processes and temporary storage before any authorized resumption. SIGINT and SIGTERM during a case drain the collector through its shutdown path. Forced termination may leave an incomplete attempt and private scratch. The host owns final reconciliation, resource high-water marks, case verdicts and boundary-results.json. A control can show grader sensitivity even when the corresponding live activation was never available. Never accept it without the matching successful live receipt.

## Journey module interface

Each file in [tests/p2a](../../features/tests/p2a) named for the lowercased case without `-1` exports three functions to its parent module.

- `async fn collect(ctx: &Context) -> Result<Observation>` owns one bounded live journey including shutdown on every path. Use `ctx.scratch` and `ctx.fixtures.bytes("media/pages.pdf")?` or `ctx.fixtures.json("wire.json")?`. Return `Observation { attempted, observed, data }` with u64 counts and a nonempty JSON object. Include the effective configuration digest as a numeric array, high-water counts, safety observations and the original denominator. Only static lowercase keys with underscores and digits, numbers, flags, arrays, objects and null may be retained. Never encode payloads as numeric arrays or retain generated strings or content hashes.
- `fn compare(data: &Value, checks: &mut Checks) -> Result<()>` records each predicate via `checks.require(condition, "name")?` for failure or `checks.witness(condition, "name")?` for missing proof. Use the exact adopted rejection names even for passing baseline assertions. Include every other required assertion. No control-aware branching.
- `fn mutate(data: &mut Value, reason: &str) -> Result<()>` changes only the designated sanitized fields. Reject unknown reasons and unavailable mutation targets. The runner handles copying, baseline validation, rejection identity, classification and exit.

Use `live::with_daemon(ctx, Observer::new(), async |live| { … })` or `live::with_profile` for the configured service and `live::with_home` for the Managed home. Await the full scope. Time out individual operations inside it. Use `live.discovery`, `live.chat`, `live.open` and `live.observer.snapshot()` to correlate wire events with a request by ID. Reject ambiguous associations. Select extra mask, document or pattern observations through `Observer::configured`. All raw observations and home salts stay in memory. Error labels must be static, content-free `Fault::Fail` or `Fault::Blocked` values.

## Independent host observations

For [AGENT-1](uar.md), isolate both the client and the tool service. For [SCHEMA-1](schema.md), arm validation supervision before dispatch. A process exit or an HTTP 400 does not prove absence of network access.

For the SCHEMA-1 policy cases, the trusted host must monitor the test runner PID and its descendants from before the policy daemon starts through shutdown. Count every attempted non-loopback connection or lookup, including DNS and denied operations. Preserve an independent content-free record with the host evidence. Use the private temporary directory `p2a-<pid>-<timestamp>` for the following exchange.

1. The runner publishes `schema-window.json` with numeric `pid`, `start_ns` and `end_ns` in Unix nanoseconds.
2. Within five seconds the host monitor atomically publishes a read-only `schema-egress.json` of at most 4096 bytes there. Include the same PID, the actual covering interval in `start_ns` and `end_ns`, and nonnegative `attempts` and `lost` counts. Never copy target names or request content.
3. A nonzero attempt count fails the case. Missing coverage or lost events block the claim. An empty log without an active monitor provides no evidence.

Bind the SHA-256 of `target/debug/p2a-watchdog` in the `watchdog` field of `schema-1.json`. The optional `pattern_base_rss_bytes` defaults to zero. Any larger value needs independent evidence that at least that many bytes belonging to other components remained resident throughout validation. A single measurement before dispatch cannot establish this floor.

For MEDIA-1 the host needs independent observations of [input rejection](media-inputs.md) and [PDF confinement](media-sandbox.md). This includes a privileged monitor outside the unprivileged test runner. The repository defines the exchange and the comparison. It does not supply the privileged monitor. Missing capabilities block acceptance. Do not launch a partial packet to discover whether these prerequisites exist.

For [HOST-1](host.md), bind the approved private error observer binary by lowercase SHA-256 in `host-1.json` under `host_monitor`. The normal frame observer deliberately excludes error text. Verify that the host can independently compare the owned request's actual native error with the value delivered to that requester. Never retain the error message or a digest of its contents in the evidence.
