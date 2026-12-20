## Context

Plan Section 7.11, FR-LIB-1 to 13. Phase 1 covers lifecycle, streamed and complete text generation, cancellation, status, engine modes Managed and Attach, the discovery record and artifact lookup.

## Goals / Non-Goals

**Goals:** Compose the public splash-core API.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- `SplashBuilder` builds a `Splash` handle. A `ChatRequest` carries messages and yields a `ChatStream` of `Result<Event, Error>`. Consumers must allow new variants or fields on `EngineMode`, `Role`, `FinishReason`, `Usage`, `Timings`, `Completion`, `Status`, `Event` and `Error`. These types are `#[non_exhaustive]`. No type from `splash-protocol` or `splash-engine` appears in the public API.
- Managed mode owns a supervisor and the chat layer in the host process. No socket is opened.
- One engine can own a RustySplash home. `SplashBuilder::reserve_engine` returns an exclusive `EngineReservation` before a server binds a listener. Its `build` method starts the process only after binding succeeds. A managed host can call `SplashBuilder::build` directly. Both paths take the same mode-0600 advisory lock on `engine.lock`. The file stays in place. The supervisor holds the lock through child teardown even if startup is cancelled.
- The owner publishes a mode-0600 `engine.json` with its process id, start time and served model id. A ready server adds its loopback address. The owner locks each new record before atomically replacing the old one. Readers check the lock on the exact record they opened so that a previous owner's address cannot become live again when another process claims the home. The PID is diagnostic. Clean shutdown removes the record. An unlocked record is stale.
- A managed host can attach to a live published address unless it requested `.exclusive_engine(true)`. An exclusive host or a host that finds an owner without an address refuses to start. A memory cap never overrides ownership. Attach mode requires a live address.
- Attach speaks HTTP to the loopback address using `reqwest`, calling the server's own chat completions route with streaming and mapping its events to the same typed `Event`s. It is behind a default-on `attach` feature. The `managed` feature is default-on.
- Attach translates HTTP and stream errors into the corresponding Rust errors. It preserves field names, context counts and request-specific engine details. An HTTP `Retry-After` takes precedence over `retry_after_seconds`. Unknown errors and context errors missing counts retain their status, code and message in `Error::Remote`.
- Cache salt: 16 random bytes created once at `~/Library/Application Support/RustySplash/install-salt` (mode 0600) and sent on every engine request. A client-supplied salt is not accepted in Phase 1. Owner decision `KBD-SCOPE-phase-1-rust-server-salt`.
- Priority on every request is Normal. Deadlines: the builder's default of 10 minutes unless the request sets a shorter one.
- `SplashBuilder::pending_limit` takes a nonzero request count. Managed mode defaults to 64 outstanding requests. Attach uses the running server's limit. A refusal at capacity returns `Error::EngineBusy` with a retry delay. Attach reads that delay from `Retry-After` on a `503 frontend_overloaded` response. A memory release conflict remains a separate error.
- Resolve a configured engine filename to an absolute path before checking and launching it so PATH cannot select a different executable. Otherwise look for `splash` beside the host executable. Require `splash.metallib` beside that binary and report missing files by path.
- The host resolves product-specific environment variables and passes home and engine paths through the builder. The library uses the user's default application-support directory when the host omits the home. It does not read `RUSTYSPLASH_*` again.
- A newer server's unfamiliar lifecycle state decodes as `LifecycleState::Unknown`. Managed status and recovery refusals read the current retry delay from the supervisor.
- Each `ChatStream` owns its forwarding task. Dropping the stream aborts the task and drops the managed request or attached response. Dropping the last managed handle requests shutdown. The API uses the host's Tokio runtime.
- A host can obtain a `ShutdownHandle` from `EngineReservation::shutdown_handle` before polling the build. This lets the host request shutdown, escalate and await cleanup during startup, serving or recovery.
- Attach disables redirects to prevent replay outside the discovered loopback endpoint. Readiness accepts 200 for ready and 503 for unavailable. Other responses fail attachment, including a 403 if the server excludes the discovery host.
- `ShutdownHandle::wait_confirmed` reports whether the supervisor joined successfully or never started. `Splash::try_shutdown` also reports discovery cleanup errors. The original convenience methods remain available.

## Risks / Trade-offs

- Attach over loopback HTTP means an attached host pays the HTTP hop the library tier was meant to avoid. The plan does not say how Attach connects; this is the simplest reading and the owner may prefer a local socket.
- Two managed hosts without a server cannot share an engine. The second is refused. Separate homes do not share a lock, so they can still compete for the same Mac's memory. The P1 scenario covers the sidecar case only.

## Phase 1 review repair

A peer can accept a connection and then withhold HTTP headers or a body. Bound readiness and status through response consumption. One request deadline includes Managed preparation and Attach sending and applies through streaming even when the consumer stops reading. Expiry must release the underlying request and report a typed terminal error. Dropping the consumer still cancels generation. The existing streaming and cancellation scenarios exercise the normal paths. They do not inject a stalled peer.
