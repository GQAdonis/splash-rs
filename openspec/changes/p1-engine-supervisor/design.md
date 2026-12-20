## Context

Upstream behaviour: `docs/discovery/engine-protocol.md` sections 1, 6, 8, 9 and 10. The engine reads frames on stdin, writes events on stdout, logs on stderr, exits 0 on stdin EOF, and never restarts itself.

## Goals / Non-Goals

**Goals:** Supervise the engine as a child process.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Command: `[binary, "serve-native", model_dir, max_context|"auto", max_memory|"auto", ...extra]`, with `--relaunch-context N` added on a relaunch, where N is the first Ready's context. `extra` is a configured list passed through unchanged; Phase 1 sets none by default. Upstream adds Apple7/8 options only when its own flags ask for them (`server/server.py` `_native_command`), so the default command on this M1 Max is the plain one.
- Environment: the host's, plus `SPLASH_ENGINE_STOPPED_BY_PARENT=1`. The child stays in the host's process group.
- The supervisor accepts up to `pending_limit` outstanding generations (positive, default 64). A full routing table or outbound buffer refuses a new submission with retryable `EngineError::Busy` before serialization. Existing streams and cancellation remain live. A route retains its slot until termination or engine failure.
- The process owns the stdout decoder and stdin writer tasks in a `JoinSet`. The shutdown handle retains the supervisor task. A supervisor panic publishes Failed.
- Discard engine stderr. Only the originating request may receive an engine-authored error message. Logs, debug output and shared state exclude that text. Diagnostic records use safe identifiers, kinds, codes and byte counts.
- Request ids count from 1 for the life of the supervisor and are never reused.
- Each request gets a bounded channel of typed events: Started, Tokens, Done, Failed. Dropping the receiver sends Cancel.
- Start: wait up to 600 s for Ready; Warming frames update a progress value. StartFailed is returned as a typed error with its kind. Kinds Configuration, Device, Model and CommandMemory are permanent.
- Failure detection: stdout EOF or read error; an Error frame of class EngineUnhealthy or ProtocolFatal; a frame that breaks ordering (an event for an unknown id, a MaskRequest or PixelsRequest, a second Ready); a StatusRequest unanswered for 30 s, probed every 10 s while any request is pending; a Cancel or Stop not answered by a terminal within 150 s.
- On failure: every pending request ends with `EngineRecovering`; SIGTERM, then SIGKILL after 15 s; the old process is reaped before a new one is spawned.
- Restart policy: 60 s of serving resets the streak; first failure relaunches at once; later ones wait min(60, 5 x 2^(streak-2)) s; the sixth short-lived failure in a row stops relaunching and the state becomes Failed, after which requests get `EngineFailed`. Memory start failures back off without counting.
- Not in Phase 1: re-running a request that had produced no output on the new engine, quarantine of request fingerprints, and the display-stall prefill change. Upstream does all three. They are listed as follow-on work.
- Normal shutdown closes stdin and allows up to 15 seconds for exit before SIGTERM, then up to 15 more before SIGKILL. A forced stop skips the remaining grace periods. Only the child owner signals the process. A shutdown request persists through launch, recovery and teardown. If the host dies, the kernel closes the pipe and the engine sees EOF.
- Shutdown and terminal failure publish Stopped or Failed before closing admission. The supervisor refuses queued and in-flight calls before the bounded final stop. Concurrent shutdown callers wait for cleanup. A recoverable fault still answers Recovering while the previous engine is reaped.
- State is published on a `tokio::sync::watch` channel. New subscribers can read the current state immediately. Their first change notification waits for a subsequent update, and multiple changes can coalesce.
- During recovery, compute retry advice when a caller asks. Before relaunch, include the remaining backoff and previous startup duration. After spawn, use the next remaining startup bound. Round up and clamp to 1–59 seconds.
- Status and release share 256 external waiter slots. At 256 queued outbound frames the supervisor refuses new external calls with Busy. Internal liveness probes and cancellation can still queue. The generation limit remains separate.
- A wait error leaves exit uncertain. Recheck with `try_wait` before signalling or restarting. If observation keeps failing, retain ownership on the live runtime and report unconfirmed shutdown. A later join can confirm delayed reaping. A failed join stays failed for subsequent callers.

## Risks / Trade-offs

- The daemon reserves time for forced termination inside its shutdown deadline. The deadline bounds how long the daemon waits for confirmation. If the OS delays reaping, a supervisor on a live runtime retains ownership until it reaps the child.
- None of the failure paths has been observed against the real engine; they are read from the source.
- Leaving out re-run means a crash fails more requests than upstream would. NFR-4 asks for queued requests to survive "where the engine supports it".
- A status probe every 10 s adds frames the engine must answer during generation. Upstream does the same.
