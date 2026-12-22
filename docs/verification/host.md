# HOST-1 and WIRE-1 error delivery

**Planned · NOT_EXERCISED.** A client can time out with the expected code before the engine rejects its request. Without the actual native frame in the delivery window, error preservation is **BLOCKED**. Do not extend deadlines, replay an error or substitute a result from the stall case.

## Host prerequisites

Both positive commands require [continuous independent coverage](coverage.md) under the [phase packet](phase-2a.md). The host must authenticate the original engine process, run, mode, request and interval and independently account for disclosure to logs or other recipients. Keep only counts, identifiers, timing and comparison outcomes. Do not capture private pipes or retain response bodies, message bytes or their digests. Missing observation or loss accounting blocks acceptance. A witnessed disclosure fails the case.

## HOST-1 journeys

The [collector](../../features/tests/p2a/host.rs) runs Managed, shuts it down and reconciles its installation, then attaches to a separately owned foreground daemon in a fresh installation. Both owners use a pending limit of one. The daemon has a 60-second service deadline. Each mode covers cold images and a PDF, a named lookup and its linked result, one strict object and an enabled reasoning stream. Compare each turn to its own frames and references. Require the installation salt and Normal priority, no dispatch for client authority overrides and a successful turn on the same owner after detach.

Keep [saturation and stalls](../../features/tests/p2a/host/pressure.rs) separate from native rejection.

- Hold one real generation open. Require typed `EngineBusy` in each mode. While the slot remains occupied, compare Attach and direct HTTP 503 `frontend_overloaded`, one positive `Retry-After` and the same `retry_after_seconds`. Require no extra dispatch or retry.
- In each mode the caller occupies its sole blocking worker during setup for 1–2 seconds and again through the original deadline while continuing to read. Require live tokens during the delivery stall, expiry 5 seconds after invocation within 0.25 seconds, no late delivery or success, and cancellation and release within 2 seconds. A missing stall blocks attribution.

## Private comparison

The [engine callback](../../crates/splash-engine/src/rejection.rs) keeps the original protocol v20 request error private before mapping. The [collector](../../features/tests/p2a/host/failures.rs) arms one route before the call. It correlates the engine PID and native request ID with the caller and, for loopback requests, the sole gateway admission in the window. Require a complete native read before delivery, no competing Done and exact code, message bytes, retryability and applicable delay. Consume the frame in memory and discard temporary comparison material. The general observer receives no error text.

| Coverage mode in order | Entry | Required delivery |
|---|---|---|
| `managed` | Managed chat, 3-second deadline | Typed `EngineRequest` with `deadline_exceeded` |
| `http` | Direct complete HTTP, 3-second timeout | HTTP 504 `server_error` / `request_timeout` with `engine_code` equal to `deadline_exceeded`. Match `Retry-After` to the applicable delay. |
| `attach` | Attach, 70-second client budget | HTTP 200 stream without `Retry-After`, matching streamed error envelope and typed `EngineRequest` |

The [requester parser](../../features/tests/p2a/host/transport.rs) checks the actual transport against [wire.json](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/wire.json). Require `retry_after_seconds` only when retryable. Direct HTTP and Attach share an owner but need distinct native request IDs. Compare classification and delay across modes. The sanitized native rows retain `engine`, `request_id`, `matched`, `retryable`, `delay`, `read_us`, `delivery_us` and `end_us` relative to each call. The two typed rows also record `streamed`.

## WIRE-1 engine loss

In mode `loss`, the [interruption collector](../../features/tests/p2a/wire/recovery.rs) arms the private route to exclude a competing native rejection. It identifies the owned child, confirms a live token frame and visible output after stream start, and signals only that child. Require zero native rejection frames and no competing Done. A competing native rejection witnessed by the independent observer fails the comparison. Require one classified error after the signal, then `[DONE]`, without success, usage or a retry header. Confirm the original child is gone, a distinct owned replacement is ready and a fresh request succeeds. Never resubmit the interrupted turn.

Both control commands use copies of the authenticated live observations. They perform no live calls or interventions.
