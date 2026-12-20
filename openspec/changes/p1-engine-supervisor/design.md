## Context

Upstream behaviour: `docs/discovery/engine-protocol.md` sections 1, 6, 8, 9 and 10. The engine reads frames on stdin, writes events on stdout, logs on stderr, exits 0 on stdin EOF, and never restarts itself.

## Goals / Non-Goals

**Goals:** Supervise the engine as a child process.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Command: `[binary, "serve-native", model_dir, max_context|"auto", max_memory|"auto", ...extra]`, with `--relaunch-context N` added on a relaunch, where N is the first Ready's context. `extra` is a configured list passed through unchanged; Phase 1 sets none by default. Upstream adds Apple7/8 options only when its own flags ask for them (`server/server.py` `_native_command`), so the default command on this M1 Max is the plain one.
- Environment: the host's, plus `SPLASH_ENGINE_STOPPED_BY_PARENT=1`. The child stays in the host's process group.
- The supervisor accepts up to `pending_limit` outstanding generations (positive, default 64). A full routing table or outbound buffer refuses a new submission with retryable `EngineError::Busy` before serialization. Existing streams and cancellation remain live. A route retains its slot until termination or engine failure.
- One reader task owns stdout and the decoder; one writer task owns stdin and takes frames from a bounded channel.- Engine stderr is discarded (the child is started with stderr closed to the null device). Discovery could not confirm that no engine log line carries token ids; owner decision, 2026-12-20.
- Request ids count from 1 for the life of the supervisor and are never reused.
- Each request gets a bounded channel of typed events: Started, Tokens, Done, Failed. Dropping the receiver sends Cancel.
- Start: wait up to 600 s for Ready; Warming frames update a progress value. StartFailed is returned as a typed error with its kind. Kinds Configuration, Device, Model and CommandMemory are permanent.
- Failure detection: stdout EOF or read error; an Error frame of class EngineUnhealthy or ProtocolFatal; a frame that breaks ordering (an event for an unknown id, a MaskRequest or PixelsRequest, a second Ready); a StatusRequest unanswered for 30 s, probed every 10 s while any request is pending; a Cancel or Stop not answered by a terminal within 150 s.
- On failure: every pending request ends with `EngineRecovering`; SIGTERM, then SIGKILL after 15 s; the old process is reaped before a new one is spawned.
- Restart policy: 60 s of serving resets the streak; first failure relaunches at once; later ones wait min(60, 5 x 2^(streak-2)) s; the sixth short-lived failure in a row stops relaunching and the state becomes Failed, after which requests get `EngineFailed`. Memory start failures back off without counting.
- Not in Phase 1: re-running a request that had produced no output on the new engine, quarantine of request fingerprints, and the display-stall prefill change. Upstream does all three. They are listed as follow-on work.
- Shutdown: close stdin, wait up to 15 s for exit 0, then SIGTERM, then SIGKILL after 15 s. `kill_on_drop` is set as a last resort. If the host dies without shutdown, the kernel closes the pipe and the engine sees EOF.
- Shutdown and terminal failure publish Stopped or Failed before closing admission. The supervisor refuses queued and in-flight calls before the bounded final stop. Concurrent shutdown callers wait for cleanup. A recoverable fault still answers Recovering while the previous engine is reaped.
- State is published on a `tokio::sync::watch` channel: Starting (with warm-up steps), Ready (with the Ready values), Recovering (with the next attempt time), Failed, Stopped.

## Risks / Trade-offs

- None of the failure paths has been observed against the real engine; they are read from the source.
- Leaving out re-run means a crash fails more requests than upstream would. NFR-4 asks for queued requests to survive "where the engine supports it".
- A status probe every 10 s adds frames the engine must answer during generation. Upstream does the same.
