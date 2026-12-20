## Context

Plan Section 9.3, P1 set, changed by owner decision `KBD-SCOPE-phase-1-rust-server-reference`: behaviour only, no comparison with upstream's server, no speed tolerance. Authored after all production code of the phase is complete, and run once at the phase boundary.

## Goals / Non-Goals

**Goals:** Write the Phase 1 behaviour scenarios and take the first baseline.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- One cucumber test target, `splash-features` test `p1` with `harness = false`. Each scenario is tagged with its contract id (`@CHAT-1` and so on) so the boundary packet can run them one at a time.
- Everything is real: the built `rustysplashd`, the built engine at `/Volumes/T7/Projects/references/splash/build/splash`, the installed 4-bit Qwen4 model, real sockets and real processes. Nothing is mocked.
- Fixture locations come from environment variables (`SPLASH_P1_ENGINE`, `SPLASH_P1_MODEL_DIR`) with the paths above as defaults. Each scenario starts its own server on an ephemeral port with a scratch application-support directory (`RUSTYSPLASH_HOME`), so runs do not touch the user's real record or salt.
- Scenarios run one at a time; the model takes about 40 seconds to load and only one engine fits in memory.
- Cleanup gives a live process 17 seconds after SIGTERM, allowing two seconds beyond the default daemon deadline. An unsuccessful exit, wait error, timeout or forced descendant cleanup counts as a shutdown failure even if no process survives. A process that already exited, including the deliberately killed LIB-3 host, needs no additional shutdown.
- No assertion on generated text. Assertions are on structure: event order, token counts, status codes, process and socket state.
- "No Python process" is checked on the server's process tree. "No TCP port listening" is checked with `lsof` on the host and engine process ids.
- The negative control of each scenario is the same scenario run with one named condition broken (for example a model directory that does not exist), which must make the run fail. It shows the scenario can fail.
- The golden-frame check for `splash-protocol` is a scenario in the same target (`@PROTO-1`).
- Baseline: the streaming scenario writes prompt tokens, completion tokens, prefill and decode times from the service's usage data to `features/target-evidence/`; the numbers are copied into `docs/discovery/baseline.md` by hand after the boundary run, marked measured, with memory state.

## Risks / Trade-offs

- Each scenario loads the model, so the whole set takes on the order of ten minutes and needs most of the Mac's memory. Other applications must be closed, which is the owner's act.
- If the engine ends a prompt straight from prefill, as upstream's oracle saw, the streaming scenario fails on its token count. That is the intended signal, and it would not say whether the cause is the engine or the Rust code.
