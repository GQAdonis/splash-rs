# Engine protocol: how the server drives `splash serve-native`

Phase 0, step 2 of `docs/splash-rs-architecture-spec-plan.md`.
Status: **documented from source, not yet exercised against a running engine.** Written 2026-12-18.

## Why this matters

Everything `splashd` does for a user eventually becomes bytes on two pipes to one child process. If this boundary is understood exactly, the Rust server can replace the Python server without touching the engine (D1), and every engine upgrade stays a binary swap. If it is misunderstood, the failures show up as hung requests, silent restarts or a quarantined user, not as compile errors. This document is the contract `splash-protocol` and `splash-engine` must implement.

## Sources

Read from the uploaded fork at `/mnt/project-files/splash` (read-only):

| File | What it owns |
|---|---|
| `runtime/engine/Protocol.hpp`, `Protocol.cpp` | Wire layout, limits, validation, encoder/decoder, incremental frame parser (engine side) |
| `runtime/engine/FdTransport.hpp`, `FdTransport.cpp` | Pipe transport, reader thread, loop wake, stop signals, exit codes |
| `runtime/engine/NativeRuntime.hpp`, `NativeRuntime.cpp` | Message handling, per-request state, failure boundary |
| `runtime/engine/Types.hpp`, `runtime/model/Model.hpp` | Enum values, request flags, sampling, thinking budget, image spans |
| `runtime/Supervision.hpp` | Every timing budget shared by engine and server |
| `runtime/main.mm` (`serveNative`, `refuseStart`) | Process entry, start failure, shutdown and flush |
| `server/protocol.py` | Python mirror of the codec (version 18, `SUPERVISION`) |
| `server/runtime.py` (`MultiplexedRuntime`) | Spawn, reader thread, writes, liveness probe, per-request checks |
| `server/backend.py` (`NativeBackend`) | Building requests, recovery, relaunch, parking and resubmission |
| `server/supervision.py` | Restart policy, crash-loop stop, quarantine |
| `dev/tests/engine/protocol_golden.txt` | Hex fixtures of every frame both sides must agree on |

Markers used below: **[src]** read directly in source; **[inf]** inferred from source but not read line-for-line; **[guess]** not verified, needs a running engine or more reading.

---

## 1. Process and transport

**Spawn [src].** The server runs:

```
<binary> serve-native MODEL_DIRECTORY MAX_CONTEXT|auto MAX_MEMORY_BYTES|auto [MAX_CACHE_DISK_BYTES] [options…] [--relaunch-context TOKENS]
```

(`server/server.py _native_command`, options from `serve_options.engine_argv`; full usage in `main.mm printUsage`.) The child gets `stdin`, `stdout` and `stderr` as pipes, inherits the environment plus `SPLASH_ENGINE_STOPPED_BY_PARENT=1`, and shares the server's process group.

| Channel | Direction | Content |
|---|---|---|
| stdin | server → engine | Client frames (binary) |
| stdout | engine → server | Engine events (binary) |
| stderr | engine → server | Human log lines; the server relays them to its console and never parses them for control |

There is no socket, no handshake from the server, and no in-process loading. The server's ctypes uses are unrelated (`document_worker.py` reads process rusage; `install/delta.py` is the installer). **[src]**

**Engine-side I/O [src].** A dedicated reader thread drains stdin into a bounded queue (default one maximum frame: 16 + 256 MiB). The loop thread takes queued bytes between ticks, so the engine keeps *reading* even while a GPU command runs, but only *handles* frames between ticks. A write to stdout blocks until complete; `SIGPIPE` is ignored and a closed pipe surfaces as `EPIPE`.

**Server-side I/O [src].** The server writes stdin non-blocking under one write lock, one whole frame at a time, from many threads (submitters, cancels, mask workers, status probes). One reader thread per engine generation reads stdout in chunks and dispatches events.

**Consequence for Rust.** One writer task that owns stdin (frames serialized whole, never interleaved) and one reader task that owns stdout. A `tokio::process::Child` with piped fds fits directly.

## 2. Framing

Every frame, both directions **[src]**:

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | Magic `"SPLH"` (`53 50 4C 48`) |
| 4 | 2 | Protocol version, u16 LE. **Currently 18** |
| 6 | 2 | Frame type, u16 LE |
| 8 | 8 | Payload length, u64 LE |
| 16 | n | Payload |

- All integers little-endian; floats are IEEE-754 f32 bit patterns, LE.
- Strings carry an explicit u32 byte length; no terminators. Status JSON's length is implied by the frame length.
- Absolute payload ceiling 256 MiB (image pixels travel inline). Each type also has a min/max payload size; out of range is fatal before the payload is read.
- Wrong magic, wrong version, a frame type the receiver does not accept (the engine rejects event types arriving on its input), or a truncated frame at EOF are **protocol-fatal**.
- There is **no version negotiation**. Both sides compare against a compiled constant. A Rust server must be built for the engine's exact version and refuse to run otherwise. **[src]**

### Frame types

| Code | Direction | Name |
|---|---|---|
| 0x0001 | → engine | Request |
| 0x0002 | → engine | Cancel |
| 0x0003 | → engine | MaskResponse |
| 0x0004 | → engine | StatusRequest |
| 0x0005 | → engine | ReleaseRequest |
| 0x0006 | → engine | Stop |
| 0x0100 | ← engine | Ready |
| 0x0101 | ← engine | Start |
| 0x0102 | ← engine | Tokens |
| 0x0103 | ← engine | MaskRequest |
| 0x0104 | ← engine | Done |
| 0x0105 | ← engine | Error |
| 0x0107 | ← engine | StatusJson |
| 0x0108 | ← engine | PromptProgress |
| 0x0109 | ← engine | StartFailed |
| 0x010A | ← engine | Warming |

(0x0106 is unused.)

## 3. Client frames (server → engine)

### Request (0x0001), fixed part 122 bytes [src]

| Off | Type | Field | Rule |
|---|---|---|---|
| 0 | u64 | requestId | Non-zero; must not be active already (duplicate is **fatal**) |
| 8 | u8 | priority | 0 Foreground, 1 Normal, 2 Background |
| 9 | u8 | constraint | 0 None, 1 TokenMask |
| 10 | u64 | absoluteDeadlineUnixMicros | Wall clock UTC; non-zero |
| 18 | u64 | remainingDeadlineMicros | Sender's remaining budget; non-zero |
| 26 | u32 | logicalMaxOutputTokens | 1..2^20 for generation; must be 0 for scoring |
| 30 | u32 | promptCount | 1..2^20 |
| 34 | u32 | imageSpanCount | ≤ 64 |
| 38 | f32 | temperature | 0 = greedy, else ≥ FLT_MIN and finite |
| 42 | f32 | topP | (0, 1] |
| 46 | u32 | topK | 0 = all |
| 50 | f32 | presencePenalty | |
| 54 | f32 | frequencyPenalty | |
| 58 | f32 | repetitionPenalty | 1.0 = none |
| 62 | f32 | minP | [0, 1] |
| 66 | u64 | seed | |
| 74 | u32 | scoreCount | 0, or 2..255 distinct ids |
| 78 | u32 | generationPromptTokens | < promptCount |
| 82 | u32 | flags | see below |
| 86 | u64 ×2 | cacheSalt lo, hi | 0 without one (server hashes the client's `cache_salt`) |
| 102 | u32 | thinkingBudget.tokens | `0xFFFFFFFF` = no budget |
| 106 | u32 | thinkingEndCount | 1..64 with a budget, 0 without |
| 110 | u32 | thinkingBudget.alsoEnds | A second token that also ends thinking |
| 114 | u32 | headTokens | End of system prompt + tools; < promptCount |
| 118 | u32 | thinkingStartCount | ≤ 8 |

Then, in order: prompt tokens (u32 each); image spans (40 bytes each: u32 offset, u32 tokens, u32 gridHeight, u32 gridWidth, u32 contentHeight, u32 contentWidth, u64 digestLo, u64 digestHi); image pixels (uint8 RGB, all spans concatenated); score tokens; thinking end tokens; thinking start tokens. The remaining length must match exactly.

Pixel bytes per span are derived from its grid with a 16-pixel patch side (`ops::kImagePatchPixels`). **[inf]** The formula looks like `gridH × gridW × 16 × 16 × 3`; confirm against `ops::ImageGrid::pixelBytes` before implementing.

**Flags [src]:**

| Bit | Name | Constraint |
|---|---|---|
| 0 | IgnoreEndOfSequence | Unconstrained, non-scoring only |
| 1 | ReturnProgress | Ask for PromptProgress events |
| 2 | StrictThinking | Unconstrained, non-scoring, needs a thinking budget |
| 3 | ThinkingReturns | Needs a budget with start tokens |

Any other bit is a request error.

**Score mode [src].** Non-empty score tokens make it a scoring request: no output tokens, text only, no constraint, neutral (greedy, no-penalty) sampling, no thinking budget. Done returns one raw logit per score token.

**Tokenization is server-side.** The engine receives token ids only. Chat templates, tokenization, image resizing into patches, and the hashing of the cache salt and image digests all happen in Python today and move to Rust (`splash-chat`). **[src]**

### Other client frames [src]

| Frame | Payload |
|---|---|
| Cancel | u64 requestId. Abandon; ends with Done(Cancelled). No-op if already ended |
| Stop | u64 requestId. Server matched a stop string; ends with Done(Stop), or cancels if before the first token. No-op if already ended |
| MaskResponse | u64 requestId, u64 maskRequestId, u32 wordCount, u32 forcedCount, then the mask words, then forced (row, token) pairs as u32 |
| StatusRequest | u64 correlationId → answered by StatusJson |
| ReleaseRequest | u64 correlationId. Give weights back now if idle; always answered by StatusJson |

## 4. Engine events (engine → server)

| Event | Payload [src] |
|---|---|
| Warming | u32 stepsDone, u32 steps. Before Ready only |
| Ready | u32 maxConcurrentRequests, u32 maxContextTokens, u8 vision, u32 vocabularySize, u32 maskRows, u32 stopCount, stop tokens |
| StartFailed | u8 kind, u8 bound, u64 requiredBytes, u64 budgetBytes, u32 planContextTokens, u32 msgLen, message. Sent instead of Ready; the process then exits |
| Start | u64 requestId, u32 lane, u32 matchedPromptTokens, u32 prefixTokens, u8 stateSource (0 none, 1 memory, 2 disk), u8 lostState, u8 reuseEnd (0 nothing matched, 1 prefix end, 2 KV without state, 3 disk read failed), u32 reuseEndTokens |
| PromptProgress | u64 requestId, u32 processedTokens, u64 elapsedMicros |
| Tokens | u64 requestId, u32 sequenceOffset, u32 count (1..4096), tokens |
| MaskRequest | u64 requestId, u64 maskRequestId, u32 wordsPerMask, u32 count (≤ 32), simulation tokens, their parents (`0xFFFFFFFF` for the root) |
| Done | u64 requestId, u8 reason (0 Stop, 1 Length, 2 Cancelled), u8 bounded, u32 promptTokens, u32 completionTokens, u64 prefillMicros, u64 decodeMicros, u64 wallMicros, u32 deduplicatedTokens, u32 draftedTokens, u32 acceptedDraftTokens, u32 speculativeCycles, u32 logitCount, f32 option logits |
| Error | u8 failureClass, u8 retryable, u32 retryAfterSeconds, u64 requestId, u8 capacityLimit (0 none, 1 memory, 2 image memory, 3 closed disk, 4 disk quota), u32 fitsTokens, u32 codeLen, u32 msgLen, code, message |
| StatusJson | u64 correlationId, JSON to end of frame. The document carries its own `schema_version` (currently 8) |

**StartFailed kinds [src]:** 0 Internal, 1 HostMemory, 2 DriverAllocation, 3 MemoryBudget, 4 ContextBudget, 5 Configuration, 6 Model, 7 Device, 8 CommandMemory. **Bounds:** 0 DeviceMemory, 1 MaxMemory, 2 Disk.

**Request error codes [src]** (`laneOutcomeWire`), with retryable flag: `deadline_exceeded` (no), `resource_timeout` (yes), `capacity_exhausted` (no), `model_result_invalid` (no), `invalid_mask_response` (no), `mask_timeout` (yes), `kv_unreadable` (yes), `kv_write_budget` (yes), `kv_disk_quota` (no), plus `invalid_request` and the protocol issue names (`limit_exceeded`, `invalid_sampling`, …) for decode-time rejections. `cancelled` and `stopped` exist in the table but are never sent as errors; they finish as Done.

**Engine-unhealthy codes [src]:** `engine_execution_failed`, `metal_execution_failed`, `metal_out_of_memory`, `protocol_encode_failed`, `allocation_failure`.

## 5. Lifecycle

### 5.1 Start

```
server                          engine
  spawn ─────────────────────────▶ parse args, load weights
                                   (may wait up to 30 s for memory)
        ◀──────── Warming(0, n)
        ◀──────── Warming(k, n)   … per warm-up step
        ◀──────── Ready            or  StartFailed + exit
  (requests may now be written)
```

- Before Ready the engine sends only Warming, and StartFailed if the start fails. Anything else, a second Ready, or Warming after Ready is protocol-fatal to the server. **[src]**
- If stdin closes before the loop starts, the engine treats it as "server gone" and stops. **[src]**
- The server allows 600 s from spawn to Ready (first start after an update compiles GPU programs; a 27B took 56 s on a 48 GB M5 Pro per the source comment). **[src]**
- A relaunch passes `--relaunch-context` with the first engine's served context, and the server adopts the **latest** Ready's `maxContextTokens`, which may be smaller. Parked requests are re-fitted to it. **[src]**
- Ready's `maxConcurrentRequests`, `vocabularySize`, `stopTokens` and `maskRows` are the engine's capability record. The gateway scheduler (D3) should take its admission ceiling from `maxConcurrentRequests`. **[inf]**

### 5.2 One request

```
Request ──▶
          ◀── Start                         (once; may be skipped if cancelled before start)
          ◀── PromptProgress*               (only with flag bit 1, during prefill)
          ◀── MaskRequest ─▶ MaskResponse   (TokenMask only, repeated)
          ◀── Tokens*                       (contiguous offsets from 0)
          ◀── Done  |  Error(RequestError)  (exactly one terminal)
Cancel / Stop ──▶ (any time; terminal still follows)
```

The server enforces these per request and treats a violation as protocol-fatal for the whole engine **[src]** (`RuntimeCall._record_*`, `_check_done`):

- Exactly one Start; Tokens before Start is fatal.
- Token offsets must be exactly contiguous; total ≤ `logicalMaxOutputTokens`.
- PromptProgress only when asked, only between Start and the first token, strictly increasing, within [matched, promptCount].
- Done: `promptTokens` equals the request's count; `completionTokens` equals tokens streamed. Reason Length means exactly the logical maximum, or fewer only if `bounded=1` (engine hit its own SSD quota or memory bound).
- Done without Start is legal only for a cancelled request with no tokens.
- Score requests: Done has no decode time, reason Stop with exactly one logit per score token, or Cancelled with none.
- Any event for an unknown request id is fatal.

**Deadlines [src].** The server reads its wall clock first, then sends both an absolute UTC deadline and the remaining budget; an infinite deadline saturates at u64 max. The engine uses the earlier of the two and fails the request at once with `deadline_exceeded` if already past.

**Request ids [src].** Assigned by the server from a counter starting at 1 that keeps counting across engine restarts. Pending requests are capped server-side (`pending_limit`, default 64).

**Token masks (structured output) [src].** For a TokenMask request the engine asks for grammar masks; the server computes them on a CPU pool and answers. One pending mask per request. Rows = simulation tokens + 1 (one before the anchor, one after each token's path in a draft tree whose parents come first). A row is `ceil(vocab/32)` u32 words, one bit per token. Unanswered for 5 s → `mask_timeout`. Late responses for ended requests are ignored. A mismatched response fails only that request. This is the one place the server does compute inside the token loop, so mask latency directly limits constrained decode speed. Bit order inside a word (bit `t % 32` of word `t / 32` means allowed) is **[inf]**.

### 5.3 Status and liveness

- The engine's reader thread keeps draining stdin even when the loop is stuck, so successful writes prove nothing. Liveness is proven only by a StatusJson answer. **[src]**
- While any request is pending, the server sends StatusRequest every 10 s. Unanswered for 30 s (`kLoopStall`) → engine marked failed. **[src]**
- A Cancel or Stop not followed by the request's terminal event within 150 s (command timeout 120 s + loop stall 30 s) → engine failed. **[src]**
- A frame write that cannot get the write lock or stalls for 30 s fails the engine. **[src]**
- The `/status` HTTP route waits only 50 ms for a live answer before serving the last one marked stale. **[src]**
- StatusJson for a correlation id the server never issued is fatal; a late answer to one it gave up on is ignored. **[src]**
- The JSON's schema (version 8) is not specified here. **[guess]** It needs its own capture from a running engine before `splash-api` reproduces `/status`.

### 5.4 Shutdown

From `runtime/Supervision.hpp` (mirrored in `server/protocol.py SUPERVISION`) **[src]**:

1. Engine stops on SIGTERM/SIGINT from its parent server, on SIGHUP from anyone, on any of them once the parent is gone, or on EOF of stdin. It stops taking work, flushes persistent-cache restore points (≤ 6 s), drains disposable cache copies (≤ 2 s), exits.
2. Server sends SIGTERM, SIGKILL after 15 s, then waits up to 15 s more.
3. Server on its own SIGTERM/first SIGINT lets in-flight requests finish for `--shutdown-timeout` (default 5 s, max 15 s), then does step 2. Second SIGINT kills the engine at once.
4. The desktop app sends one signal and kills the process group after 30 s.

Because the engine shares the server's process group, a group-wide Ctrl+C reaches both. With `SPLASH_ENGINE_STOPPED_BY_PARENT=1`, the engine ignores signals that did not come from its parent so the server can drain first. A Rust `splashd` must set that variable and keep the engine in its process group to get the same behavior. **[src]**

Exit codes (sysexits) **[src]**: 0 clean EOF/stop, 76 `EX_PROTOCOL` protocol failure, 70 `EX_SOFTWARE` engine failure, 74 `EX_IOERR` I/O failure, 64 `EX_USAGE` bad command line, 65 `EX_DATAERR` model root unusable.

## 6. Errors and failure classes

Three classes, carried in Error's first byte **[src]**:

| Class | Value | Request id | Effect |
|---|---|---|---|
| RequestError | 1 | Required, non-zero | Ends that request; stream continues |
| EngineUnhealthy | 2 | Must be 0 | Engine closes the stream and exits; supervisor replaces it |
| ProtocolFatal | 3 | Must be 0 | Framing no longer trusted; stream closes |

Rules worth copying exactly:

- A malformed client frame that names a request is a RequestError for that request; one that names none (id 0, or header-level damage) is ProtocolFatal.
- Any exception inside the engine loop becomes exactly one EngineUnhealthy error, then the stream closes.
- An event the engine cannot encode is reported as `protocol_encode_failed` (EngineUnhealthy).
- `retryAfterSeconds` is only legal on retryable errors. `capacityLimit` and `fitsTokens` only on request errors; the server turns these into a "prompt over context" style answer.
- On the server side, any per-request invariant violation (section 5.2) is treated as ProtocolFatal for the whole generation, not just that request.

## 7. Supervision and recovery (server policy, not wire)

All in `server/supervision.py` and `backend.py` **[src]**. These belong in `splash-engine`'s supervisor, not in the protocol crate.

- **Relaunch.** First failure after a full 60 s probation relaunches at once. Consecutive short-lived failures back off 5 s, doubling, capped at 60 s. Relaunching stops for good at the crash-loop count (`2 + ceil(log2(60/5))` = 6 short-lived failures in a row). Memory-related start failures (HostMemory, DriverAllocation, MemoryBudget, ContextBudget) retry indefinitely without counting toward the crash loop. Configuration, Device, Model and CommandMemory are permanent: no relaunch. A missing executable is permanent.
- **No overlap.** A new engine is spawned only after the old one has exited, because two models in memory would exhaust a Mac sized for one.
- **Parking.** Requests whose engine died before their first token are parked and resubmitted (rebuilt, not replayed) to the relaunched engine after being re-fitted to its context. Requests that already streamed tokens fail.
- **Quarantine.** Each request has a SHA-256 fingerprint of its frame (minus id, deadlines and other excluded fields). If the same fingerprint was in flight at two consecutive engine failures that a request could have caused (fault signal, or exit with `engine_execution_failed`/`metal_execution_failed`/`protocol_fatal`), it is refused for one hour. Kills, `metal_out_of_memory` and start failures do not count.
- **Retry-After.** Refusals during a restart estimate time to Ready from the previous start, capped at 59 s so standard OpenAI and Anthropic SDKs honor it.

**Implication for D5 (per-user ownership).** Quarantine is keyed by request content, not user. In a multi-user gateway one user's poisoned request can quarantine an identical request from someone else. Probably acceptable, but it should be a conscious choice.

## 8. Concurrency model, end to end

- The engine multiplexes many requests on one stream, identified by request id. Its own scheduler (lanes, batching, prefill slicing) decides order; the server only admits.
- The server does no batching. Calls are written directly once admitted under `pending_limit`.
- CPU work in the server per request: tokenization and templating before the request, image preprocessing, grammar masks during decode, detokenization and stop-string search on Tokens. Stop strings are matched server-side and turned into a Stop frame.

## 9. Does D2 hold?

**Yes. D2 holds as written.**

The plan's flip condition was "the engine is loaded in-process by Python rather than spoken to over a transport." The source shows the opposite:

- `server/runtime.py` launches the engine with `subprocess.Popen` and talks to it only through stdin/stdout frames. No Python module loads engine code (the only `ctypes` uses are for process rusage and the installer).
- `runtime/main.mm` builds `serve-native` around `FdTransport(STDIN_FILENO, STDOUT_FILENO)`.
- The protocol is versioned, exhaustively validated on both sides, and pinned by `dev/tests/engine/protocol_golden.txt`, so upstream maintains it as a real boundary.
- Crash isolation is designed in: the engine reports one EngineUnhealthy and exits; the server relaunches, parks and quarantines.

Notes that sharpen D2 without changing it:

1. **Version pinning is strict.** No negotiation exists. `splash-protocol` should pin `PROTOCOL_VERSION = 18` and `STATUS_SCHEMA_VERSION = 8`, and `splashd` should refuse an engine that speaks anything else. Each engine upgrade means checking the protocol version and regenerating fixtures, so "binary swap" holds only while the version is unchanged.
2. **The golden file is the conformance suite.** `protocol_golden.txt` gives hex for every frame in both directions. A Rust codec that round-trips these is byte-compatible. This is a fixture-based behavior check, not a new test suite; whether to wire it into anything is Travis's call.
3. **The supervision budgets are a shared contract.** `Supervision.hpp` constants (30 s loop stall, 120 s command timeout, 15 s stop, 60 s probation, 30 s start retry, 5 s mask wait) must be mirrored in Rust and re-checked on each engine upgrade.
4. **Tier 3 (in-process) evidence.** `NativeRuntime` takes bytes in and gives bytes out through a `ByteSink`, and `FdTransport` is the only part that knows about fds. A C ABI that feeds `receive()` and collects output from a sink looks feasible without changing engine logic. That is a hint for Phase 0 step 8, not a finding. **[inf]**

## 10. Open items for Phase 0

| # | Item | How to settle |
|---|---|---|
| 1 | Status JSON schema v8 contents | Capture from a running engine; read `ServingRuntime` status provider |
| 2 | Exact image pixel byte formula | Read `ops::ImageGrid::pixelBytes` |
| 3 | Mask bit order within a word | Read `server/constraints.py` and the engine's mask apply |
| 4 | Fields excluded from the request fingerprint | Read `_UNFINGERPRINTED` in `server/protocol.py` |
| 5 | Process-hop cost per token | Measure in the Phase 0 baseline (Tokens frames are small; expect negligible) |
| 6 | Full `serve-native` option list and which server flags map to it | Read `server/serve_options.py engine_argv` |
| 7 | Behavior on a protocol version mismatch at startup | Run a mismatched server once; confirm the engine exits with 76 |
