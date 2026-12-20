# Phase 1 pre-boundary review, 2026-12-20

Phase: phase-1-rust-server, Execute. Status of the code: implemented. Status of this review: reviewed by reading only.
Nothing in the workspace has been compiled, linted or run. Every finding rests on source and pinned dependency source.

Reviewers: four independent `reviewer` role agents (read-only tools), one per area, each given the code and the
review skills, not the builder's conclusions. Consolidated by the session lead, who also wrote much of the code:
the consolidation is not independent. The external adversarial judge was not used (owner consent still open).

Tags: CONFIRMED = the reviewer read the code (and dependency source where relevant) that proves it. PLAUSIBLE = reasoned, not proven.

## Verdict

- Architecture: sound. Dependency direction is right, the engine and protocol crates are HTTP-free, no engine type
  leaks through the splash-core API, backpressure and cancellation follow ownership, content stays out of logs.
- Not ready for the acceptance run as it stands: 1 hard-rule violation, 7 HIGH findings. None is a proven compile error.
- No reviewer found a line they expect to fail compilation or clippy. That is a reading result, not a compiler result.

## HIGH

| # | Where | Finding | Failure | Fix |
|---|---|---|---|---|
| H1 | crates/splash-core/src/managed.rs:97-107, builder.rs:163-180 | Engine ownership is check-then-act: the discovery record is written only after the engine is Ready (up to 600 s). CONFIRMED, found by two reviewers. | Desktop host and sidecar start together; both load 31 GB of weights on a 64 GB Mac. SIDE-1 only holds if the second starts after the first is Ready. | Take an exclusive advisory lock on `<home>/engine.lock` (`std::fs::File::try_lock`, stable since 1.89) before spawning; hold the File in ManagedBackend; write the record right after the lock. |
| H2 | crates/splash-core/src/discovery.rs:42-75 | Stale record judged by `kill(pid, 0)` only; `started_at` never compared. CONFIRMED. | After power loss the pid is reused; rustysplashd refuses to start until someone deletes the file, and the message tells the operator to stop an innocent process. | The lock from H1 is the liveness test (`try_lock_shared` fails while held). |
| H3 | bins/rustysplashd/Cargo.toml:13, src/serve.rs:150 | rustysplashd depends on axum. AGENTS.md: splash-api is the only crate that depends on Axum. CONFIRMED. | Hard rule broken; an axum bump touches two crates. | Add `splash_api::serve(listener, …, shutdown)`; drop axum from the binary. |
| H4 | crates/splash-api/src/lib.rs:53-67, routes.rs:73-77 | Unauthenticated loopback API has no Host or Origin check. CONFIRMED. | Any web page can POST /v1/memory/release with no preflight and drop the weights; DNS rebinding can post chat completions and read /status. | A layer that refuses a non-loopback Host and any Origin header; allowed hosts in ApiConfig so Phase 5 can add tailnet names. |
| H5 | crates/splash-engine/src/serving.rs:152-153 | No cap on pending requests (upstream caps at 64). Absence CONFIRMED, chain PLAUSIBLE. | A burst fills the engine's stdin queue, the write stalls past 30 s, the supervisor kills a healthy engine and every user's stream ends. The refusal that exists is `EngineError::Io`, indistinguishable from a broken pipe. | `PENDING_LIMIT` (64, configurable) checked in submit; return a typed retryable `engine_busy`. |
| H6 | crates/splash-engine/src/supervisor.rs:115-118, 139-146; process.rs:198 | Shutdown and give-up await the child without serving the command inbox; state still says Ready. CONFIRMED. | Callers wait up to 45 s, or forever if the child survives SIGKILL; HTTP graceful shutdown stalls. | Close and drain the inbox with a refusal before stopping; publish Failed before terminate; use the bounded stop on give-up. |
| H7 | bins/rustysplashd/src/serve.rs:126-133, 209-225 | Start order differs from design.md: binds first, and on AddrInUse polls the engine build for 2 s. CONFIRMED. | A busy port spawns an engine, starts a load, then SIGKILLs it. | With H1 the ownership check runs before bind; until then return the Bind error without polling. |

## MEDIUM

- M1 Attach mode flattens typed errors into `Error::Remote` and drops Retry-After (splash-core/src/sse.rs:68-77, attach.rs:176-186). A Managed build can silently become Attach, so a host's `EngineRecovering`/`ContextLength` handling never fires. Map the server's codes back; carry the counts in the envelope. CONFIRMED.
- M2 Public types later phases must extend are exhaustive: EngineMode, Role, FinishReason, Usage, Timings, Completion, Status (splash-core/src/types.rs, status.rs). Add `#[non_exhaustive]` now while all consumers are in the workspace. CONFIRMED.
- M3 Engine-authored free text reaches logs, errors and published state (splash-engine/src/serving.rs:287, 304; supervisor.rs:123, 145; launch.rs:88). Same unconfirmed content risk as the stderr that was just discarded. Log code and byte count only. Owner question: may a request error's message go back to the client that sent it? PLAUSIBLE.
- M4 Spawned tasks have no owner: reader, writer and supervisor JoinHandles are dropped (process.rs:126-127, engine.rs:118). A supervisor panic leaves state Ready and every call returns Stopped with no log line. Keep and abort/await the handles. CONFIRMED.
- M5 Shutdown during recovery returns before the old engine is gone (supervisor.rs:270-272; kill_on_drop does not wait). A fast restart spawns a second engine while the first holds the weights. PLAUSIBLE.
- M6 Shutdown has no operator bound: 5 s grace then up to 45 s of engine stop; a second SIGTERM is swallowed (serve.rs:167-177). The scenarios cannot see an ungraceful stop: `Server::stop` SIGKILLs after 15 s and reports no survivors (features/src/procs.rs:22, 256-276). CONFIRMED.
- M7 Body limit is 128 MiB, hardcoded, not configurable; the design says 32 MiB, configurable (splash-api/src/state.rs:10; serve.rs:148). CONFIRMED.
- M8 Effective configuration is never printed; RUSTYSPLASH_LOG is env only; body limit and grace period are constants (serve.rs:87-89, logging.rs:8). The standard requires all three sources and a printable result. CONFIRMED.
- M9 Per-token allocation on the SSE path: a serde_json::Value tree, id/model clones and three text copies per content event (splash-api/src/stream.rs:35-44, 127). Use borrowed Serialize structs and `Event::json_data`. No measurement, so no speed claim. CONFIRMED.
- M10 Three places decide which request fields are refused: splash-api REFUSED_FIELDS, splash-core `unsupported_fields`, splash-chat `UnsupportedField` (dead: its only caller passes an empty list). Keep one, in splash-api. CONFIRMED.
- M11 GET /v1/models sends a status request down the engine pipe on every call (routes.rs:40-49). Chat UIs poll it. PLAUSIBLE.
- M12 Server-side error logs carry no request id (splash-api/src/error.rs:148, 173-177, 220). Instrument the request future with a span. CONFIRMED.
- M13 A cancelled `build()` can leave a record naming its own pid and lock itself out (managed.rs:107-111). Resolved by H1. PLAUSIBLE.

## Scenario suite (features/)

- S1 Negative controls are judged by exit 101 alone (adopted-contract.json; features/tests/p1.rs:72-74). A compile error, a missing fixture or a leftover process also exits 101. neg-side-2 passes if the sidecar never starts. Each control should assert which Then step failed. CONFIRMED.
- S2 LIB-2's "the generation did not finish by itself" cannot fail: after the drop nobody reads the stream (features/src/bin/p1-host.rs:169-179, 201). CONFIRMED.
- S3 The engine under test is not the pinned one the packet checks: scenarios run /Volumes/T7/Projects/references/splash/build/splash; the packet checks vendor/splash HEAD (features/src/fixtures.rs:31). CONFIRMED.
- S4 An aborted run leaves a server holding the model; the next entry uses a new home and loads a second engine (features/src/server.rs:83-91). PLAUSIBLE.
- S5 Three spec requirements have code and no scenario (NOT_EXERCISED): sidecar exits when its parent goes; a second server is refused naming the pid; a non-loopback bind is refused.
- S6 Low: lsof warnings fail LIB-1 (procs.rs:164-171, add -w); ambient RUSTYSPLASH_* variables reach the server under test (server.rs:77-79); port chosen then released (server.rs:44-51).

Changing S1 to S3 changes acceptance content. That needs a signed contract amendment, not an edit.

## LOW

- L1 LifecycleState is also the wire format and has no catch-all; a newer server breaks an older attached app (status.rs:8-12). Add `#[serde(other)] Unknown`.
- L2 Blocking file I/O in ManagedBackend::drop (managed.rs:347-359).
- L3 splash-core reads RUSTYSPLASH_HOME and RUSTYSPLASH_ENGINE itself (home.rs:19, locate.rs:39); configuration is resolved in two places.
- L4 Code and adopted design disagree: no "configured install directory" step in engine lookup; `exclusive_engine(bool)` against `.exclusive_engine(max_memory)`; no override for a second managed host.
- L5 `Recovering { retry_in }` is a stale snapshot; a first relaunch tells clients to retry at once during a start that takes minutes (state.rs).
- L6 `subscribe()` does not do what its doc says (engine.rs:48, 178); use `mark_unchanged`.
- L7 Token path: every loop turn scans all routes and builds a new Sleep (supervisor.rs:183, 216); each stdout chunk is copied twice (process.rs:267).
- L8 Derived Debug on StatusView prints nested engine JSON (splash-protocol/src/status.rs:22, 97).
- L9 ChatBody buffers the body twice through serde flatten (splash-api/src/request.rs:52-94).
- L10 Stream decoder is quadratic while output keeps ending in U+FFFD (splash-chat/src/decode.rs:50-54); inherited from the library.
- L11 Wrong method on a served path answers 404, not 405 (splash-api/src/lib.rs:63); documented as intended.
- L12 minijinja `debug` feature is on by default; errors carry context variables in debug builds. Nothing leaks today (template.rs:155-167).
- L13 Unused workspace dependencies: tokio-util, tokio-stream, tower (Cargo.toml:32, 33, 42).
- L14 An invalid RUSTYSPLASH_LOG silently becomes info; every failure exits 1; `rustysplash status` prints "no server" to stdout; SIGHUP unhandled.
- L15 An existing shared --home keeps its mode; another local user could plant engine.json (home.rs:68-73). PLAUSIBLE.
- L16 The CLI depends on the daemon package and so links the server stack to print a status.

## Dependencies

Checked against the live registry with `cargo search` on 2026-12-20: all 20 crates.io dependencies are at the newest
published version (tokio 1.54.2, tokio-util 0.7.20, tokio-stream 0.1.19, futures 0.3.34, bytes 1.12.2, serde 1.0.230,
serde_json 1.0.157, thiserror 2.0.21, tracing 0.1.45, tracing-subscriber 0.3.24, axum 0.8.9, tower 0.5.3, clap 4.6.10,
uuid 1.29.3, rand 0.10.5, nix 0.32.0, tokenizers 1.0.0, minijinja 3.1.0, reqwest 0.13.5, serde-saphyr 3.1.0).
`git ls-remote`: the cucumber and gherkin forks are pinned at their current HEADs. `rustup check`: 1.100.1 is the
newest stable. Root Cargo.toml and versions.toml agree. Cargo.lock is stale (lists toml, not serde-saphyr); the first
cargo command rewrites it, so the first build must not use --locked.

Features: minijinja now has `json` (the Qwen4 template uses `tojson` 8 times). tokenizers lacks `normalizers`;
the Qwen4 tokenizer has `normalizer: null`, so Phase 1 is unaffected, but a second model family will fail at load.

## Still unconfirmed

- minijinja 3.1.0 `Environment<'static>: Send + Sync` (inferred, not asserted). One line in template.rs settles it at build:
  `const _: fn() = || { fn shared<T: Send + Sync>() {} shared::<ChatTemplate>(); };`
- `futures::future::BoxFuture` under `default-features = false, features = ["std"]`.
- clap 4.6.10 derive handling of `visible_alias` and `value_parser`.
- That hyper drops the handler future on client disconnect (no SSE keep-alive, so cancellation during a long prefill depends on it).
- Clippy lints new in 1.100.1.

## Recommendations, in order

1. Before any build: fix H1+H2+H7 together (one lock), H3, H4, H5, H6; add the Send + Sync assertion. These are code-only and inside Phase 1 scope.
2. Owner decisions needed first: M3 (engine messages to clients), M7 (body limit value), S1-S3 (contract amendment for the negative controls, LIB-2 and the engine pin), L4 (design or code), whether H4's Origin refusal is acceptable for the Phase 6 browser client.
3. Then M1, M2, M4, M5, M6, M8, M10, M12: cheap now, costly after hosts depend on the API.
4. Leave M9, M11, L7 until a measurement names them; the standard forbids speed claims without one.
5. Then run the acceptance packet once, with other applications closed (swap was 12 GB used at 11:10 UTC).

## The uncomfortable thing

This code was written by agents and reviewed by agents of the same model family, by reading. Seven HIGH findings in
code its authors called complete, including a broken hard rule, says the pre-flight pass checked that calls exist,
not that the design holds. The reviewers each read only the opening of most skill files they were given. And the
build has still never run: the review found no compile error, which is weak evidence that there is none.
