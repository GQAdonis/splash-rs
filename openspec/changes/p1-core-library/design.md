## Context

Plan Section 7.11, FR-LIB-1 to 13. Phase 1 covers lifecycle, streamed and complete text generation, cancellation, status, engine modes Managed and Attach, the discovery record and artifact lookup.

## Goals / Non-Goals

**Goals:** Compose the public splash-core API.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Public types: `Splash`, `SplashBuilder`, `EngineMode { Managed, Attach }`, `ChatRequest`, `Message`, `ChatStream` (a `Stream` of `Result<Event, Error>`), `Event { Content(String), Done(Completion) }`, `Completion { finish_reason, usage, timings }`, `Status`, `Error`. `Event` and `Error` are `#[non_exhaustive]`. No type from `splash-protocol` or `splash-engine` appears in the public API.
- Managed mode owns a supervisor and the chat layer in the host process. No socket is opened.
- Discovery record: `~/Library/Application Support/RustySplash/engine.json`, mode 0600, holding the process id, start time, served model id and, when a server is listening, its loopback address. It is written by `rustysplashd`. It is removed on clean shutdown; a record whose process id is not alive is stale and is replaced.
- A managed host does not write an address, because it has no listener. It writes the record without one, so a second host can see that an engine already holds the weights and refuse to start another unless told to (`.exclusive_engine(max_memory)`).
- Managed mode checks the record first. A live record with an address means attach instead of spawning. Attach mode requires one and fails clearly without it.
- Attach speaks HTTP to the loopback address using `reqwest`, calling the server's own chat completions route with streaming and mapping its events to the same typed `Event`s. It is behind a default-on `attach` feature. The `managed` feature is default-on.
- Cache salt: 16 random bytes created once at `~/Library/Application Support/RustySplash/install-salt` (mode 0600) and sent on every engine request. A client-supplied salt is not accepted in Phase 1. Owner decision `KBD-SCOPE-phase-1-rust-server-salt`.
- Priority on every request is Normal. Deadlines: the builder's default of 10 minutes unless the request sets a shorter one.
- Engine binary lookup: explicit path, then `splash` beside the host executable, then the configured install directory. `splash.metallib` must be beside the binary; a missing file is a start error naming the path looked for.
- Dropping a `ChatStream` cancels the request. Dropping `Splash` without `shutdown` stops a managed engine. The API is async and never builds its own Tokio runtime.

## Risks / Trade-offs

- Attach over loopback HTTP means an attached host pays the HTTP hop the library tier was meant to avoid. The plan does not say how Attach connects; this is the simplest reading and the owner may prefer a local socket.
- Two managed hosts with no server between them cannot share an engine; the second is refused. The P1 scenario covers the sidecar case only.
