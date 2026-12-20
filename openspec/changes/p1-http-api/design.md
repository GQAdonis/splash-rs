## Context

Plan Section 7.4, Phase 1 rows. Upstream's documented shapes: `vendor/splash/docs/api.md`, read before the code is written. Upstream's server is never run, so shapes are taken from its documentation and source, not from transcripts.

## Goals / Non-Goals

**Goals:** Serve chat completions over HTTP.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Routes: `POST /v1/chat/completions`, `GET /v1/models`, `GET /v1/models/{id}`, `GET /health`, `GET /ready`, `GET /status`, `POST /v1/memory/release`. Nothing else is mounted; other paths return 404 in the OpenAI error shape.
- Streaming: `text/event-stream`; each event is `data: ` plus a `chat.completion.chunk` JSON object; the first chunk carries the assistant role, later ones content deltas, the last a `finish_reason`; then `data: [DONE]`. Complete: one `chat.completion` object with `usage`.
- Finish reasons: engine Stop maps to `stop`, Length to `length`. A cancelled request sends nothing further.
- When HTTP detects a disconnect, dropping the response drops the `ChatStream` and requests cancellation. Buffered input or an undetected network loss can delay this.
- HTTP and stream errors share an `error` object with `message`, `type` and `code`. A recovery response returns 503 `engine_recovering` with `Retry-After` from 1 to 59 seconds. Error events can carry `retry_after_seconds`. A failed engine returns 500 `engine_failed`. An engine awaiting readiness returns 503.
- Field errors can include `param`. Context overflow returns 400 with `prompt_tokens` and `limit` when the library supplies them. Only the originating caller receives request-specific engine messages, with `engine_code` and `retryable`.
- Rejections kept from upstream's documentation: `n` other than 1 and `logprobs`. Fields of Phase 2a (tools, tool_choice, response_format, images, reasoning controls) are refused with 400, not ignored.
- `ApiConfig.body_limit_bytes` defaults to 32 MiB. Larger requests receive 413 `request_too_large`.
- An admission refusal before generation returns HTTP 503 with `frontend_overloaded` and a positive `Retry-After` in seconds. Attempting to release memory during active work still returns HTTP 409 with `engine_busy`.
- `GET /ready` is 200 only while the engine state is Ready. `GET /health` is 200 whenever the process is up. `GET /status` returns the typed status as JSON. There is no authentication in Phase 1; the server binds loopback only.
- A host can mount `splash_api::router` with a running `Splash` handle. The daemon passes its bound loopback listener, handle receiver, API configuration and shutdown signal to `splash_api::serve`. Only `splash-api` depends on Axum. The daemon owns the serving task and handles I/O errors.
- Before a handler runs, reject every `Origin` header and require one approved `Host` with an optional numeric port. An absolute request target must agree. HTTP/2 callers mounting the router may supply the authority instead of Host. The middleware returns 403 without echoing header values. This also covers health, status, memory release and fallback routes.
- `ApiConfig.allowed_hosts` can narrow the default set of `localhost`, `127.0.0.1` and `[::1]`. It cannot add arbitrary names. The browser client in Phase 6 will need a separate decision on Origin.
- The request span correlates errors by request ID. Logs use the registered route pattern, method, status, timings and counts. They exclude bodies, raw path values and engine message text.

## Risks / Trade-offs

- Shapes are read, not compared with a running upstream. A client that depends on a field Phase 1 omits will fail in Phase 2a's comparison, not here.
- No authentication is acceptable only because the bind is loopback. The binary must enforce that.
