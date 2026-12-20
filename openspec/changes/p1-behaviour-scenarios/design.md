## Context

Plan Section 9.3, P1 set, changed by owner decision `KBD-SCOPE-phase-1-rust-server-reference`: behaviour only, no comparison with upstream's server, no speed tolerance. Authored after all production code of the phase is complete, and run once at the phase boundary.

## Goals / Non-Goals

**Goals:** Write the Phase 1 behaviour scenarios and take the first baseline.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- One cucumber test target, `splash-features` test `p1` with `harness = false`. Each scenario is tagged with its contract id (`@CHAT-1` and so on) so the boundary packet can run them one at a time.
- Everything is real: the built `rustysplashd`, the built engine at `/Volumes/T7/Projects/references/splash/build/splash`, the installed 4-bit Qwen4 model, real sockets and real processes. Nothing is mocked.
- Binding 3 pins both source checkouts to 4e1b206cf26bef6f6b897a04bb91c05f39651b55. Check both revisions and the signed SHA-256 values of the reference executable and adjacent Metal library before building. Launch from those exact locations. Reject conflicting fixture or control overrides. Use the installed Qwen4 model and workspace debug server. Each scenario has a scratch home, isolated from the user's real record and salt.
- Scenarios run one at a time; the model takes about 40 seconds to load and only one engine fits in memory.
- Cleanup gives a live process 17 seconds after SIGTERM, allowing two seconds beyond the default daemon deadline. Count a failed host shutdown after stdin EOF, unsuccessful exit, wait error, timeout or forced PID cleanup even if fallback cleanup succeeds. Only the deliberately killed and reaped LIB-3 host skips the EOF wait.
- No assertion on generated text. Assertions are on structure: event order, token counts, status codes, process and socket state.
- "No Python process" is checked on the server's process tree. "No TCP port listening" is checked with `lsof` on the host and engine process ids.
- Each control changes one condition. Require exit 101 and one fresh post-cleanup receipt identifying the selected scenario, run, command, intended assertion and typed cause. Reject setup, parsing, cleanup and hook errors, extra failures and unrelated skips. A bad model path could previously produce the same exit as a working assertion. CHAT-1 now requires a valid one-token completion with fewer than two chunks.
- For LIB-2, observe one active request after first content and record the ready engine PID and counters. Dropping the stream must leave zero active requests on the same engine within 30 seconds with exactly one more cancellation and no other counter changes. Retaining the stream must show normal completion instead. Quiescence alone cannot distinguish these outcomes.
- The golden-frame check for `splash-protocol` is a scenario in the same target (`@PROTO-1`).
- The streaming scenario records token counts and timings in its command evidence directory. Record the baseline in `docs/discovery/baseline.md` after the boundary run with the memory state and evidence reference.

## Risks / Trade-offs

- Each scenario loads the model, so the whole set takes on the order of ten minutes and needs most of the Mac's memory. Other applications must be closed, which is the owner's act.
- If the engine ends a prompt straight from prefill, as upstream's oracle saw, the streaming scenario fails on its token count. That is the intended signal, and it would not say whether the cause is the engine or the Rust code.
