# Engine protocol: the server-to-engine boundary

OpenSpec change `p0-engine-protocol`, tasks 1.1 and 1.2. Status: **implemented** (document written; not reviewed; nothing checked against a running engine).

Source: `vendor/splash` at commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55` (`git ls-tree HEAD vendor/splash` and `git -C vendor/splash rev-parse HEAD` agree; working tree clean). Paths below are relative to `vendor/splash`.

This file replaces an earlier version that described protocol version 18 from an unpinned copy. Section 12 lists what changed.

## How to read this document

Every claim about the engine carries one of two marks.

- **read**: read in the source at the pinned commit. The file and line or function follow in brackets. A read claim says what the code says. It does not say the built engine was observed doing it.
- **unverified**: not confirmed. The reason is given, and Section 13 names the check that would settle it.

Nothing in this document was run. No engine, server, test, build or script was executed to write it. The engine was built from this commit on 2026-12-19 (`docs/decisions/0001-toolchain.md`) and has not been started.

Not read line by line, so claims that rest on them are marked unverified where it matters: `server/protocol.py` `_validated_request` (L926-1087) and `_decode_event` (L1417-1702); `runtime/engine/NativeArguments.cpp`; the nested sections of `runtime/engine/Status.cpp`; most of `runtime/engine/Engine.cpp`; most of `server/backend.py` outside recovery, parking and drain.

No prompt or completion content appears here. Fixture bytes in `dev/tests/engine/protocol_golden.txt` are named, not copied.

## 1. Process and transport

- The engine is a separate process. The server starts it with `subprocess.Popen(command, stdin=PIPE, stdout=PIPE, stderr=PIPE, bufsize=0, env=dict(os.environ, SPLASH_ENGINE_STOPPED_BY_PARENT="1"))`. **read** [server/runtime.py `_spawn` L716-729]
- The command is `[binary, "serve-native", model_root, *engine_argv]` plus `--relaunch-context` on a relaunch and the Apple7/8 flags. **read** [server/server.py `_native_command` L1364-1406]
- The engine reads client frames on stdin and writes events on stdout: `FdTransport transport(STDIN_FILENO, STDOUT_FILENO)`. **read** [runtime/main.mm L331]
- stderr carries log lines, which the server relays. **read** [server/runtime.py `_launch_startup_attempt` L1204-1312]
- There is no socket between server and engine. `server/unix_socket.py` is the server's HTTP listener option (`--host unix:PATH`), not the engine transport. **read** [server/unix_socket.py L1-40]
- The engine opens no listening socket in the transport path read here. **read** [runtime/engine/FdTransport.cpp, whole file]. That no other engine code opens one is **unverified** (not every engine file was read).
- The engine child stays in the server's process group. **read** [server/runtime.py L716-729]
- The transport object is created before the arguments are parsed, so a start refused for a bad argument is still reported as a frame. **read** [runtime/main.mm `serveNative` L328-426, `refuseStart` L299-322]

### serve-native arguments

Usage, as printed by the engine: **read** [runtime/main.mm `printUsage` L146-172]

```
serve-native MODEL_DIRECTORY MAX_CONTEXT|auto MAX_MEMORY_BYTES|auto [MAX_CACHE_DISK_BYTES]
  [--kv-format int8|bf16|nvfp4] [--state-format fp32|bf16] [--cached-states int8|exact]
  [--decode-share SHARE] [--gpu-share PERCENT] [--max-image-patches PATCHES]
  [--persistent-cache on|off] [--cache-dir DIRECTORY] [--max-cache-disk-writes BYTES]
  [--cache-history-spacing TOKENS] [--idle-release SECONDS|off] [--idle-sleep prevent|allow]
  [--ane on|off] [--activations auto|bf16] [--weights original|auto]
  [--relaunch-context TOKENS] [--ple-memory BYTES|auto|off] [--ple-file-cache on|off|auto]
  [--expert-memory BYTES|auto|off] [--sparse-kv-memory BYTES|auto] [--kv-spill always]
  [--verify-rows auto|all] [--max-concurrent-requests REQUESTS]
```

On Apple7/8 hosts (M1 and M2) only: `[--ane-ffn-share SHARE] [--ane-ffn-minimum-rows ROWS] [--ane-calibration again] [--prefill-mode bounded|full] [--prefill-bound-ms MILLISECONDS] [--prefill-bound-scope buffer|command] [--contended-prefill-rows ROWS]`. **read** [runtime/main.mm L146-172]. The server decides "Apple7/8" from the sysctl brand string matching `Apple M[12]`. **read** [server/serve_options.py `apple7_or_8`, L595-640]

The mapping from `splash serve` options to these arguments is pinned by a fixture, one line per case, for example `defaults → auto auto`, `--max-context 100K --max-memory 32G → 102400 34359738368`, `--max-cache-disk 0 → auto auto 0`, `--gpu-share 60 → auto auto --gpu-share 60`, `--max-image-pixels 1048576 → auto auto --max-image-patches 4096`, relaunch `→ auto auto --relaunch-context N`. **read** [dev/tests/engine/native_command_golden.txt; server/serve_options.py `engine_argv` L1465-1478]. What each option means is in `runtime/engine/NativeArguments.hpp`. **read**. How the engine parses them (`NativeArguments.cpp`) was not read: parsing errors and defaults are **unverified**.

Other facts about the start: the engine needs `splash.metallib` in its executable's directory; the default cache root is `~/Library/Caches/Splash/prefix-cache`. **read** [runtime/main.mm `bootstrapConfig` L222-266]

## 2. Framing

- Frame = 16-byte header, then payload. Header: 4 bytes magic `SPLH`, u16 protocol version, u16 frame type, u64 payload length. **read** [runtime/engine/Protocol.hpp L22-24; server/protocol.py `_HEADER = "<4sHHQ"` L61]
- All integers are little-endian. f32 values are sent as IEEE bit patterns. **read** [runtime/engine/Protocol.cpp encoders L676-844; server/protocol.py struct formats L61-94, host little-endian assertion L96-100]
- **Protocol version is 20.** `kProtocolVersion = 20` **read** [runtime/engine/Protocol.hpp L21]; `PROTOCOL_VERSION = 20` **read** [server/protocol.py L19]. Every frame in the golden fixture starts `53504c481400`. **read** [dev/tests/engine/protocol_golden.txt]
- **Status schema version is 8.** `kStatusSchemaVersion = 8` **read** [runtime/engine/Protocol.hpp L25]; `STATUS_SCHEMA_VERSION = 8` **read** [server/protocol.py L23]
- Largest payload: 256 MiB (`kAbsoluteMaxFramePayloadBytes`). **read** [Protocol.hpp L28]
- Per-type payload bounds on the engine side: Request 122 bytes to 256 MiB; Cancel and Stop exactly 8; MaskResponse 24 to 24 + (maxMaskWords + forcedWords) x 4; StatusRequest and ReleaseRequest exactly 8; GpuShare exactly 12; ImagePixels 13 to 12 + 12,582,912. **read** [Protocol.cpp `payloadBounds` L78-115]
- The engine's parser accepts only client frame types. An event type arriving at the engine is `unknown_frame_type`. **read** [Protocol.cpp `parseHeader` L1280-1303; dev/tests/engine/protocol_test.cpp L716-722]
- The server's parser accepts only event types, and has its own bounds per event. **read** [server/protocol.py `_parse_header` L1745-1771, `_payload_bounds` L817-869]
- The engine reads stdin on its own thread in 64 KiB reads into a queue bounded at 16 bytes + 256 MiB. **read** [runtime/engine/FdTransport.hpp L41-42; FdTransport.cpp]
- The server writes frames under one write lock and reads stdout on one reader thread in 64 KiB reads. **read** [server/runtime.py `_write_bytes` L1324-1441, `_reader_loop` L1543-1574]

Limits (`ProtocolLimits` defaults): status JSON 32 MiB; error string 1 MiB; prompt tokens 2^20; output tokens 2^20; token batch 4096; simulation tokens 32; mask words 2^20; image spans 1024; image patch side 16 pixels. **read** [Protocol.hpp L111-122]. The serving engine narrows `maxSimulationTokens` to `targetVerifyRows` and `maxMaskWords` to words-per-token x (targetVerifyRows + 1), and takes the patch side from the model. **read** [runtime/engine/Bootstrap.mm L120-125]

## 3. Version negotiation

There is none.

- Each side compares the header version with its own compiled constant. A different value is `ProtocolFatal`, code `unsupported_version`. Engine: **read** [Protocol.cpp `FrameParser::parseHeader` L1280-1303]. Server: **read** [server/protocol.py `_parse_header` L1745-1771]. A unit test pins the engine side. **read** [dev/tests/engine/protocol_test.cpp `testHeaderFailures` L708-710]
- No frame carries a list of versions, a capability set or a feature flag. Ready carries capabilities of the model and plan (Section 5), not of the protocol. **read** [Protocol.hpp L207-239, L316-333]
- The engine writes first (Warming, Ready or StartFailed). So a server on another version rejects the engine's first frame. An engine on another version rejects the first client frame. What the process then does (exit code, stderr text) is **unverified**; from `loopEnded` the expected exit is 76 (Section 7).
- The status document has its own version. The server refuses a snapshot whose `schema_version` is not 8. **read** [server/backend.py L1131]

## 4. Client frames (server to engine)

Type codes: Request 0x0001, Cancel 0x0002, MaskResponse 0x0003, StatusRequest 0x0004, ReleaseRequest 0x0005, Stop 0x0006, GpuShare 0x0007, ImagePixels 0x0008. **read** [Protocol.hpp L33-42]

### Request (0x0001)

Fixed part, 122 bytes. **read** [Protocol.hpp L127-153; server/protocol.py `_REQUEST`, `_request_frame` L1105-1167]

| Offset | Type | Field |
|---|---|---|
| 0 | u64 | requestId (non-zero) |
| 8 | u8 | priority: 0 Foreground, 1 Normal, 2 Background |
| 9 | u8 | constraint: 0 None, 1 TokenMask |
| 10 | u64 | absoluteDeadlineUnixMicros |
| 18 | u64 | remainingDeadlineMicros |
| 26 | u32 | logicalMaxOutputTokens |
| 30 | u32 | promptCount |
| 34 | u32 | imageSpanCount |
| 38 | f32 | temperature |
| 42 | f32 | topP |
| 46 | u32 | topK |
| 50 | f32 | presencePenalty |
| 54 | f32 | frequencyPenalty |
| 58 | f32 | repetitionPenalty |
| 62 | f32 | minP |
| 66 | u64 | seed |
| 74 | u32 | scoreCount |
| 78 | u32 | generationPromptTokens |
| 82 | u32 | flags |
| 86 | u64 | cacheSalt low half |
| 94 | u64 | cacheSalt high half |
| 102 | u32 | thinking budget tokens; 0xFFFFFFFF means none |
| 106 | u32 | thinkingEndCount |
| 110 | u32 | alsoEnds |
| 114 | u32 | headTokens |
| 118 | u32 | thinkingStartCount |

Then, in order: prompt tokens (u32 each); image spans, 40 bytes each (u32 offset, u32 tokens, u32 gridHeight, u32 gridWidth, u32 contentHeight, u32 contentWidth, u64 digest low, u64 digest high); score tokens; thinking end tokens; thinking start tokens. **read** [Protocol.hpp L143-152; Protocol.cpp `decodeRequest` L846-950]

- A request carries no pixels. **read** [Protocol.hpp L149-152; Protocol.cpp L930 `pixelsOmitted = true`]
- Flags: bit 0 IgnoreEndOfSequence, bit 1 ReturnProgress, bit 2 StrictThinking, bit 3 ThinkingReturns. **read** [runtime/model/Model.hpp RequestFlag; Protocol.hpp `kReturnProgressFlag`; server/protocol.py L231-246]
- Priority, finish reason and salt types: **read** [runtime/engine/Types.hpp L10-70]
- The trailing bytes must equal exactly (score + thinking end + thinking start) x 4 after the prompt and spans. **read** [Protocol.cpp L846-950]

Validation the engine applies (`validateRequest`): id non-zero; priority in {0,1,2}; constraint in {0,1}; no unknown flag bits; both deadlines non-zero; a scoring request has logicalMax 0, any other 1 to 2^20; prompt 1 to 2^20 tokens; at most 1024 image spans, each a valid grid, sorted, non-overlapping, inside the prompt; generationPromptTokens and headTokens below promptCount; scoring is text-only, 2 to 255 distinct score tokens, neutral sampling, no constraint, no thinking budget; sampling ranges (temperature 0 or finite and at least FLT_MIN, topP in (0,1], minP in [0,1], presence and frequency within 2 in magnitude, repetition finite and above 0); thinking end 1 to 64 tokens, thinking start at most 8; IgnoreEOS only when unconstrained and not scoring; StrictThinking and ThinkingReturns need a budget. **read** [Protocol.cpp `validateRequest` L301-430; runtime/model/Model.hpp L106-123, L148-172, L245-270]

The engine checks what only it knows at submit: vocabulary, context window, vision and the per-image patch cap. A failure there is a request error with code `invalid_request`. **read** [runtime/engine/Engine.hpp L300-303; runtime/engine/NativeRuntime.cpp `handleRequest` L206-261]

Deadline: the engine uses the smaller of (absolute deadline minus its own wall clock) and the remaining micros. Zero left is a request error `deadline_exceeded`. **read** [NativeRuntime.cpp L206-261]. The server writes both; an unbounded deadline saturates at u64 max. **read** [server/runtime.py `_wire_deadline` L212-224]

Cache salt: 128 bits. The engine shares cached KV and states only between requests of the same salt; zero means none. **read** [Types.hpp CacheSalt]. Upstream derives it as BLAKE2b, 16-byte digest, person `splash-salt`, of the client's `cache_salt` string, read little-endian, and sends zero when the client gives none. **read** [server/request_fields.py `cache_salt` L111-123; server/protocol.py L1105-1167]. Upstream has no tenant salt: the value is whatever the client sent.

Request ids are chosen by the server, counting from 1 per server process. **read** [server/runtime.py L671]. An id already active is `ProtocolFatal` (`invalid_request_id`, "request id is already active"). **read** [NativeRuntime.cpp L206-261, L70-73]. An id may be reused after its request ended. **read** [dev/tests/engine/native_loop_wire_test.cpp `testCancelledIdIsReusableInTheSameInput` L559, name only]

### Other client frames

| Frame | Payload | Behaviour |
|---|---|---|
| Cancel 0x0002 | u64 requestId | Ends the request as Cancelled. Unknown or ended id is ignored. A cancel at or after the deadline is counted timed out. **read** [Protocol.hpp L207-239; NativeRuntime.cpp L263-275; Engine.cpp L177-180] |
| MaskResponse 0x0003 | u64 requestId, u64 maskRequestId, u32 wordCount, u32 forcedCount, u32 words, u32 forced values | Answers a MaskRequest. `forced` is pairs of (mask row, token). Unknown request is ignored. A maskRequestId or word count that does not match the pending request fails that request with `invalid_mask_response`. **read** [Protocol.hpp L207-239; Protocol.cpp L970-998; NativeRuntime.cpp `handleMask` L277-295] |
| StatusRequest 0x0004 | u64 correlationId | Answered by StatusJson with the same id. **read** [NativeRuntime.cpp `handleStatus` L304-309] |
| ReleaseRequest 0x0005 | u64 correlationId | Asks the engine to release its weights. Answered by StatusJson whose `weights` section says released. **read** [Protocol.hpp L263-271; NativeRuntime.cpp L317-320] |
| Stop 0x0006 | u64 requestId | Ends the request with finish reason Stop. A request that has generated nothing is cancelled instead. Unknown id ignored. **read** [Engine.cpp L182-187; Engine.hpp L307-310] |
| GpuShare 0x0007 | u64 correlationId, u32 percent | Sets the share of time the GPU is kept at work, 50 to 100. Answered by StatusJson with a `gpu_share` section. A percent outside 50..100 is `ProtocolFatal`. Sent before Ready, it waits for Ready. **read** [Protocol.hpp L282-291; Protocol.cpp `decodeGpuShare` L1040-1054; NativeRuntime.cpp L322-328; Types.hpp L205] |
| ImagePixels 0x0008 | u64 requestId, u32 span index, pixel bytes | One image per frame, uint8 RGB. Length must be gridHeight x 16 x gridWidth x 16 x 3 for the 16-pixel patch (the patch side is the served vision tower's and is not in the frame). **read** [Protocol.hpp L293-302; runtime/ops/Vision.hpp `imagePixelBytes` L104-139; server/protocol.py L303-305] |

Mask words: one row is ceil(vocabularySize / 32) u32 words. **read** [Model.hpp `maskWordsPerToken` L686-688]. The engine tests token t at bit (t mod 32), least significant first, of word (t / 32). **read** [runtime/model/Runtime.cpp L4815-4816; runtime/metal/kernels/decode/sampling.metal L43]. A row that permits no token fails the request. **read** [Runtime.cpp L4806-4813]. Upstream's server fills the words with the `llguidance` numpy bitmask and sends its raw bytes. **read** [server/constraints.py L7, L34, L99, L112]. That library's bit layout is not in this repository, so "upstream's bytes equal the engine's layout" is **unverified** (it must hold for upstream to work; a Rust mask producer needs it stated, not assumed).

## 5. Engine events (engine to server)

Type codes: Ready 0x0100, Start 0x0101, Tokens 0x0102, MaskRequest 0x0103, Done 0x0104, Error 0x0105, StatusJson 0x0107, PromptProgress 0x0108, StartFailed 0x0109, Warming 0x010A, PixelsRequest 0x010B. 0x0106 is not used. **read** [Protocol.hpp L44-54]

Fixed sizes: Ready 21, Start 27, PromptProgress 20, Tokens 16, MaskRequest 24, PixelsRequest 12, Done 62, Error 27, StatusJson 8, StartFailed 26, Warming 8. **read** [Protocol.cpp L28-49; server/protocol.py L61-94]

| Event | Payload | Notes |
|---|---|---|
| Warming 0x010A | u32 stepsDone, u32 steps | Before Ready, once weights are held and as each warm-up step ends. steps > 0, stepsDone <= steps. **read** [Protocol.hpp L304-314; Protocol.cpp validators L453-672] |
| Ready 0x0100 | u32 maxConcurrentRequests, u32 maxContextTokens, u8 vision, u32 vocabularySize, u32 maskRows, u32 stopCount, u32 stop tokens | Sent once. maskRows = maxSimulationTokens + 1. vision is true when the image patch cap is non-zero. **read** [Protocol.hpp L316-333; Bootstrap.mm `readyEventFor` L128-139; NativeRuntime.cpp `announceReady` L157-172] |
| StartFailed 0x0109 | u8 kind, u8 bound, u64 requiredBytes, u64 budgetBytes, u32 planContextTokens, u32 msgLen, message | Instead of Ready. Kinds: 0 Internal, 1 HostMemory, 2 DriverAllocation, 3 MemoryBudget, 4 ContextBudget, 5 Configuration, 6 Model, 7 Device, 8 CommandMemory. Bound: 0 DeviceMemory, 1 MaxMemory, 2 Disk. **read** [Protocol.hpp L443-466; Bootstrap.mm `startFailedEvent` L141-178; main.mm `refuseStart` L299-322] |
| PixelsRequest 0x010B | u64 requestId, u32 count, u32 span indices | Span indices ascending, non-empty. The engine asks for the images its start or resume must encode, past the prefix it restores. The request starts once each has arrived. **read** [Protocol.hpp L376-388; Engine.cpp `awaitsPixels` L2337-2358] |
| Start 0x0101 | u64 requestId, u32 lane, u32 matchedPromptTokens, u32 prefixTokens, u8 stateSource, u8 lostState, u8 reuseEnd, u32 reuseEndTokens | stateSource: 0 None, 1 Memory, 2 Disk. reuseEnd: 0 NothingMatched, 1 PrefixEnd, 2 KvWithoutState, 3 DiskReadFailed. lane < 8. **read** [Protocol.hpp L207-239; Types.hpp L105-232; runtime/metal/abi/ExecutionGeometry.h L42] |
| PromptProgress 0x0108 | u64 requestId, u32 processedTokens, u64 elapsedMicros | Only for requests with the ReturnProgress flag. **read** [Protocol.hpp L207-239; NativeRuntime.cpp L206-261] |
| Tokens 0x0102 | u64 requestId, u32 sequenceOffset, u32 count, u32 tokens | 1 to 4096 tokens. sequenceOffset is the count emitted before this batch. Token ids, not text. **read** [Protocol.cpp L453-672; NativeRuntime.cpp `tokens` L459-486] |
| MaskRequest 0x0103 | u64 requestId, u64 maskRequestId, u32 wordsPerMask, u32 count, u32 simulation tokens, u32 parents | Constrained requests only. maskRequestId counts from 1 per engine. One pending mask per request. parents form a tree: parents[0] is 0xFFFFFFFF, parents[row] < row. The answer holds count + 1 rows. **read** [Protocol.cpp L453-672; NativeRuntime.cpp `maskRequested` L488-506; Model.hpp L523] |
| Done 0x0104 | u64 requestId, u8 reason, u8 bounded, u32 promptTokens, u32 completionTokens, u64 prefillMicros, u64 decodeMicros, u64 wallMicros, u32 deduplicatedTokens, u32 draftedTokens, u32 acceptedDraftTokens, u32 cycles, u32 logitCount, f32 logits | reason: 0 Stop, 1 Length, 2 Cancelled. bounded only with Length. A scoring request returns 2 to 255 finite logits, reason Stop, no completion. prefill = start to first token; decode = first token to end; wall = arrival to end. **read** [Protocol.cpp L453-672; NativeRuntime.cpp `completed` L512-531] |
| Error 0x0105 | u8 failureClass, u8 retryable, u32 retryAfterSeconds, u64 requestId, u8 capacityLimit, u32 fitsTokens, u32 codeLen, u32 msgLen, code, message | Section 7. **read** [Protocol.hpp L207-239] |
| StatusJson 0x0107 | u64 correlationId, JSON bytes | Non-empty, at most 32 MiB. Answers StatusRequest, ReleaseRequest and GpuShare. **read** [Protocol.cpp L453-672; NativeRuntime.cpp L304-328] |

An event that breaks its own rules is not sent: the engine reports `protocol_encode_failed` as EngineUnhealthy and closes. **read** [NativeRuntime.cpp `send` L380-416]

### Status JSON

One function builds the document for both the status event and upstream's `/status`. **read** [runtime/engine/Status.hpp L82-83]. Top-level keys written, in order: `schema_version`, `ready`, `maximum_context_tokens`, `memory_pressure`, `thermal_state`, `admission`, `loop`, `gpu_share`, `identity`, `memory_plan`, `memory_actual`, `memory_governor`, `memory_audit`, `weights`, `streamed_table`, `streamed_experts`, `kv_spill` (conditional), `ane_ffn`, `kv`, `state`, `disk`, `cache`, `draft_context`, `verify_rows`, `model_timing`, `constraint_masks`, `images`, `scheduler`, `active_requests`, `requests`, `metrics`, `warmup`, `metal`. **read** [runtime/engine/Status.cpp L798-910, by search for the writer calls; keys after `metal` may exist]. The contents of the nested sections and which keys are optional are **unverified**. The `status_json` line in the golden fixture carries a document whose text says schema version 6; it is an opaque test payload, not the engine's schema. **read** [dev/tests/engine/protocol_golden.txt]

## 6. Lifecycle

### Start

1. Server spawns the engine (Section 1). It starts the engine before it loads the tokenizer. **read** [server/server.py L1663-1675 and following]
2. Engine may send Warming frames, then exactly one Ready, or one StartFailed. **read** [main.mm `serveNative` L328-426]
3. The engine retries a start refused for memory for up to 30 s (`kStartRetryWindow`), polling every 200 ms, before it reports StartFailed. **read** [runtime/Supervision.hpp; main.mm L328-426]
4. The server waits up to 600 s for Ready (`START_TIMEOUT_SECONDS`). **read** [server/supervision.py]
5. Server-side order rules, each fatal to the engine if broken: only Warming or StartFailed before Ready; no Warming after Ready; no second Ready; no StartFailed after Ready. **read** [server/runtime.py `_dispatch_message` L1598-1700]
6. The server refuses to submit before Ready and never starts an engine from a submit. **read** [server/runtime.py `submit` L854-918]

### One request

Request, then (if it has images the engine must encode) PixelsRequest and one ImagePixels per requested span, then Start, optional PromptProgress, then Tokens batches with MaskRequest and MaskResponse exchanges if constrained, then exactly one terminal: Done or a request-class Error. Order of PixelsRequest before Start: **read** [Protocol.hpp L376-382; Engine.cpp L913, L1092, L1159 call `awaitsPixels` at start and resume]. A resume after suspension can ask for pixels again. **read** [Engine.cpp L1241 comment, L2337-2358]. "Exactly one terminal" on a capacity failure is pinned by a test name only. **read** [dev/tests/engine/native_loop_wire_test.cpp `testCapacityFailureHasOneTerminalFrame` L424]. That holds on every path is **unverified**.

The upstream server enforces per-call ordering of Start, progress, tokens and Done. **read** [server/runtime.py `_record_start` L372, `_record_progress` L380-399, `_record_tokens` L401-425, `_check_done` L434-497]. An event naming an unknown request id is fatal to the engine. **read** [server/runtime.py `_require_call` L1702-1709]

Masks: the engine waits at most 5 s (`kMaskWait`) for a MaskResponse, then fails the request with `mask_timeout` (retryable). **read** [Engine.cpp L21-23, L326-329; Supervision.hpp]. The server computes masks off the reader thread and sends 4 x wordsPerMask x rows bytes; a failed computation cancels the request. **read** [server/runtime.py `_submit_mask` L1748-1805]

Pixels: the server sends one ImagePixels frame per requested span, off the reader thread; a failure cancels the request. **read** [server/runtime.py `_submit_pixels` L1811-1843]. The engine holds staged pixels under a byte limit; over the limit is `limit_exceeded`, staging contention is `image_staging_busy` (retryable), wrong span or size is `invalid_image_pixels`. **read** [Engine.cpp `reservePixels` L2311-2335, `providePixels` L2360-2390]. The value of the staging limit (`pixelStagingBytes`) was not found: **unverified**.

### Concurrency

- Ready's maxConcurrentRequests is the lane count. The build maximum is 8 and the default is 4. **read** [runtime/metal/abi/ExecutionGeometry.h L42, L47; Model.hpp L713, L730]. Upstream's `--max-concurrent-requests` default 4: **read** [dev/tests/engine/native_command_golden.txt]
- The server keeps at most `pending_limit` calls outstanding (default 64; the server passes its queue size). **read** [server/runtime.py `__init__` L588-701; server/server.py L1663-1675]
- Frames of different requests interleave on both pipes; the request id ties them. **read** [server/runtime.py `_dispatch_message` L1598-1700]

### Shutdown

- The engine treats stdin EOF as a shutdown request and exits 0. EOF before the loop starts counts too. **read** [FdTransport.cpp `run` L310-372, L105-110]
- Signals: the engine installs handlers for SIGTERM, SIGINT and SIGHUP and ignores SIGPIPE. With `SPLASH_ENGINE_STOPPED_BY_PARENT=1` and its parent alive, SIGTERM and SIGINT act only when sent by that parent; SIGHUP always acts; with the parent gone, any of them acts. Without the variable, any of them acts. An inherited ignored SIGHUP stays ignored. **read** [FdTransport.cpp L443-478]
- The upstream server stops the engine by closing stdin, sending SIGTERM, sending SIGKILL after 15 s (`kStop`), and waiting 15 s more. **read** [server/runtime.py `_stop_process` L1992-2030; Supervision.hpp L12-32]
- After a healthy exit the engine closes its persistent cache within 6 s (`kFlush`). **read** [main.mm L328-426; Supervision.hpp]
- Server drain: new requests get 503 `server_shutdown`; requests the engine has not started end at once; started ones get the drain time (default 5 s, at most 15 s) to finish. **read** [server/backend.py `drain` L1913-1937; server/server.py `_drain` L1509-1533; Supervision.hpp L12-32]

## 7. Errors

### Failure classes

1 RequestError, 2 EngineUnhealthy, 3 ProtocolFatal. A request error ends one request and keeps the stream. Anything else closes the connection. **read** [Protocol.hpp L60-64; Protocol.cpp `connectionMustClose` L1141-1143; NativeRuntime.hpp L46-55]

Error frame rules: requestId is set if and only if the class is RequestError; code is non-empty; retryAfterSeconds only when retryable; capacity fields only on RequestError. **read** [Protocol.cpp validators L453-672]

### Protocol issue codes

`bad_magic`, `unsupported_version`, `unknown_frame_type`, `frame_too_large`, `invalid_payload_length`, `truncated_frame`, `invalid_request_id`, `invalid_enum_value`, `invalid_deadline`, `invalid_sampling`, `invalid_count`, `invalid_constraint`, `invalid_error_classification`, `limit_exceeded`, `integer_overflow`, `allocation_failure`. **read** [Protocol.hpp L68-86; Protocol.cpp L1056-1183]

Classification: header faults and length faults are ProtocolFatal. A bad Request payload is RequestError when its id is readable and non-zero, else ProtocolFatal; if the id is already active it is upgraded to ProtocolFatal. A bad MaskResponse or ImagePixels with a readable id fails that request (`invalid_mask_response`, `invalid_image_pixels`). Allocation failure while decoding is EngineUnhealthy. **read** [Protocol.cpp `requestIssue` L63-68, `validatePayloadLength` L117-141, `decodeFrame` L1195-1234; NativeRuntime.cpp `receive` L42-83]

### Request error codes from the engine

| Code | Retryable | Source |
|---|---|---|
| `deadline_exceeded` | no | **read** [Types.hpp `laneOutcomeWire` L150-182] |
| `resource_timeout` | yes | same |
| `capacity_exhausted` | no | same; carries capacityLimit (0 None, 1 Memory, 2 ImageMemory, 3 ClosedDisk, 4 DiskQuota) and fitsTokens |
| `model_result_invalid` | no | same |
| `invalid_mask_response` | no | same |
| `mask_timeout` | yes | same |
| `kv_unreadable` | yes | same |
| `kv_write_budget` | yes | same |
| `kv_disk_quota` | no | same |
| `invalid_image_pixels` | no | same |
| `limit_exceeded` (pixel limit) | no | same |
| `image_staging_busy` | yes | same |
| `invalid_request` | not read | **read** [NativeRuntime.cpp L206-261] for the code; its retryable flag is **unverified** |

Cancelled and stopped requests end with Done, never Error. **read** [Types.hpp L150-182]

### Engine-level codes

`metal_out_of_memory`, `metal_execution_failed`, `engine_execution_failed` **read** [NativeRuntime.cpp `executionFailed` L134-150]; `protocol_encode_failed` **read** [NativeRuntime.cpp L380-416]. A failed write to stdout closes the connection without marking the engine unhealthy. **read** [NativeRuntime.cpp L380-416]

### Exit codes

0 clean EOF or shutdown; 76 (EX_PROTOCOL) protocol failure; 70 (EX_SOFTWARE) engine failure; 74 (EX_IOERR) I/O failure; 64 (EX_USAGE) usage error; 65 (EX_DATAERR) model root error. **read** [FdTransport.hpp NativeProcessExit; FdTransport.cpp `loopEnded` L405-416; main.mm `reportFailure` L178-195]. On an engine failure with an unhealthy Metal backend the engine calls `_exit` without teardown. **read** [main.mm L328-426]. A start refusal writes its stderr report, then StartFailed. **read** [main.mm L299-322]

## 8. Cancellation

- Cancel and Stop are the only ways to end a running request from the server. Both are no-ops for an unknown or ended id. **read** [NativeRuntime.cpp L263-275]
- Cancel ends with Done reason Cancelled. Stop ends with Done reason Stop if any token was generated, else Cancelled. **read** [Engine.cpp L177-187]
- The engine acknowledges by sending the request's terminal. The upstream server gives it 150 s (`end_acknowledgement` = command timeout 120 s + loop stall 30 s) and then fails the engine. **read** [server/supervision.py `Thresholds.of` L55-66; server/runtime.py `_end_call` L1443-1463, `_probe_liveness` L1491-1527]
- The upstream server sends Stop when it matches a stop sequence in decoded text. **read** [server/backend.py `submit` L1383-1405]
- A late MaskResponse or ImagePixels for a request that already ended is ignored. **read** [Engine.cpp L193-200, L2360-2363]
- How quickly a cancel takes effect inside a running GPU command is **unverified**.

## 9. Supervision budgets

One set of numbers is shared by the engine header, the Python table and a golden line. **read** [runtime/Supervision.hpp; server/protocol.py `SUPERVISION` L683-690; dev/tests/engine/protocol_golden.txt `supervision` line]

| Budget | Value |
|---|---|
| Command timeout | 120 s |
| Loop stall | 30 s |
| Stop | 15 s |
| Probation (short-lived) | 60 s |
| Start retry window | 30 s |
| Mask wait | 5 s |
| GPU wait limit | 5 s |
| Flush | 6 s |
| Drain | 2 s |

Server-only numbers: start timeout 600 s; liveness interval 10 s; status answer 30 s; write progress 30 s; backoff base 5 s, cap 60 s; Retry-After at most 59 s; quarantine 3600 s. **read** [server/supervision.py]

## 10. Restart behaviour (what the Python server does)

The engine never restarts itself. Everything here is server logic. **read** [server/supervision.py, whole file; server/backend.py L694-1115; server/runtime.py L1204-1312, L1875-2030]

How the server detects a failed engine:
- stdout EOF or read error. **read** [runtime.py `_reader_loop` L1543-1574, `_output_end` L1577-1589]
- An Error frame of class EngineUnhealthy or ProtocolFatal, or an event that breaks the server's own rules. **read** [runtime.py `_dispatch_error` L1711-1732, `_dispatch_message` L1598-1700]
- A status probe unanswered for 30 s. The server probes every 10 s while calls are pending, because the engine's reader thread keeps draining stdin even when its loop is stuck. **read** [runtime.py `_probe_liveness` L1491-1527]
- A frame write that makes no progress for 30 s. **read** [runtime.py `_write_bytes` L1324-1441]
- A cancel or stop not acknowledged within 150 s. **read** [runtime.py L1443-1463, L1505-1511]

What it does then:
1. Sends SIGTERM, SIGKILL after 15 s; fails every pending call. **read** [runtime.py `_begin_generation_failure` L1875-1967]
2. Waits for the old engine to exit before it spawns a new one. If the old one outlives SIGKILL, recovery is blocked and parked requests are ended. **read** [backend.py `_relaunch` L969-1027; runtime.py L1204-1312]
3. Applies the restart policy. **read** [supervision.py `RestartPolicy.after` L186-205]:
   - An engine that served 60 s or more resets the streak.
   - First failure of a streak: relaunch at once.
   - Later ones: wait min(60, 5 x 2^(streak - 2)) seconds, so 5, 10, 20, 40, 60.
   - The sixth short-lived failure in a row stops relaunching (`CRASH_LOOP_FAILURES = 6`). The server then exits; requests get 500 `engine_failed`. **read** [supervision.py; backend.py `_failed` L708-741]
   - Start failures of kinds Configuration, Device, Model and CommandMemory are permanent: no relaunch. **read** [supervision.py `permanent` L160-165]
   - Start failures for memory (HostMemory, DriverAllocation, MemoryBudget, ContextBudget) back off but neither count toward the streak nor clear it. **read** [supervision.py L186-205]
   - A failure while the engine ran only re-runs is relaunched at once and counts toward nothing. **read** [backend.py L718-724]
4. Relaunches with `--relaunch-context` set to the first Ready's context and with the last GPU share. **read** [server/server.py L1663-1675; runtime.py L920-971]
5. On M1 and M2 only: after a macOS display-stall abort the relaunch command shortens prefill. **read** [server/server.py `_shorter_prefill_after_display_stall` L1409-1444]. The baseline Mac for this project is an M1-class host if `apple7_or_8()` matches it; whether it does is **unverified** here.

Requests across a restart:
- A request whose output had not begun is parked and re-run once on the new engine, refitted to the new context. A request with output already begun, a cancelled one or one already re-run ends with an error. **read** [backend.py `_park_locked` L1785-1810, `_claim_parked_locked` L1029-1047, `_fit_to_context` L597-611]
- While recovering, new requests get 503 `engine_recovering` and admitted ones 503 `runtime_unavailable`, with Retry-After from the last start time, 1 to 59 s. **read** [backend.py `_recovery_error_locked` L1102-1115, `_recovery_retry_after_locked` L1059-1089]
- Quarantine: a request fingerprint in flight at each of the last two request-causable failures is refused with 400 `request_quarantined` for an hour. Request-causable means code `engine_execution_failed`, `metal_execution_failed` or `protocol_fatal`, or death by SEGV, BUS, ILL, ABRT, FPE or TRAP. **read** [supervision.py L147-157, `Quarantine` L219-250; backend.py `_count_failure` L946-967, `_admit` L1423-1433]
- The fingerprint is SHA-256 over every request field except requestId, priority, both deadlines and seed. It includes the cache salt and the prompt tokens. It is keyed by content, not by user. **read** [server/protocol.py `_UNFINGERPRINTED` L1282-1290, `request_fingerprint` L1294-1307]

Diagnostics that hold content: with `SPLASH_CRASH_TRACE=1` the server keeps a ring of wire bytes and dumps it on failure. Those bytes include prompt tokens. **read** [server/runtime.py L673-675, L1380, L1563]. The engine's own stderr line for first-token timing carries ids and timings only. **read** [NativeRuntime.cpp L459-486]. That no engine stderr line carries token ids or text is **unverified** (not every log site was read).

## 11. D2: child process or in-process

The plan's D2 says: drive the engine as a supervised child process over its frame protocol; flip only if upstream loads the engine in-process.

What the source says:
- The Python server starts the engine with `subprocess.Popen` and three pipes. **read** [server/runtime.py L716-729]
- The engine's only serving entry point read here is `serve-native`, which binds the transport to stdin and stdout. **read** [runtime/main.mm L331, `main` L535-555]
- No Python extension module, `ctypes` or `cffi` load of the engine was seen in the files read (`server/runtime.py`, `server/protocol.py`, `server/supervision.py`, `server/server.py` in part, `server/backend.py` in part). A whole-tree search for such a load was not done: **unverified** for files not read.

Finding: the source at the pinned commit **supports** the plan's choice. It does not contradict it. This document does not decide D2. Task 1.3 and Travis confirm or flip it.

## 12. What changed from version 18 to version 20

The earlier version of this document described version 18. In the history of `runtime/engine/Protocol.hpp` the constant goes from 18 to 20 in one commit, `81c212a1` (2026-12-12, "Bound image transfers and wait for a failed engine to exit before relaunch"); no commit sets it to 19. **read** [`git log -S"kProtocolVersion = N;" -- runtime/engine/Protocol.hpp` for N in 17..20; `git diff d2ebbc17 81c212a1 -- runtime/engine/Protocol.hpp`]

Wire changes: **read** [that diff; `git diff d2ebbc17 HEAD -- runtime/engine/Types.hpp`]
1. Header version field is 20.
2. New client frame GpuShare 0x0007 (u64 correlationId, u32 percent).
3. New client frame ImagePixels 0x0008 (u64 requestId, u32 span index, pixels).
4. New event PixelsRequest 0x010B (u64 requestId, u32 count, u32 span indices).
5. The request no longer carries image pixels after the spans. Pixels are pulled by the engine, one image per frame, and only for images it must encode.
6. `maxImageSpans` 64 to 1024.
7. New request error codes `invalid_image_pixels`, `limit_exceeded` (pixel limit), `image_staging_busy`.
8. New constant `kLeastGpuSharePercent = 50`.

Unchanged: the 16-byte header layout, the 122-byte request fixed part and its offsets, every other payload layout, the status schema version (8), `runtime/Supervision.hpp` and `server/supervision.py` (no diff between `d2ebbc17` and the pin).

Server-side changes in the same range, by diff size only: `server/runtime.py` (596 lines changed), `server/backend.py`, `server/server.py`, `server/protocol.py`. **read** [`git diff --stat d2ebbc17 HEAD`]. The commit title names one behavioural change: the server now waits for a failed engine to exit before it relaunches. The rest of that server diff was not read line by line.

Corrections to the earlier document that are not protocol changes: the image byte formula, the fingerprint exclusions and the serve-native option list were open items there and are settled by reading here (Sections 4, 10, 1).

## 13. Open items and the check that settles each

Each item is **unverified**. Each check needs the built engine and a model directory; none has been run. "Harness" means a process that spawns `splash serve-native` with pipes and reads and writes frames, or upstream's server where stated.

| # | Open item | Why unverified | Check against a running engine | What to look for |
|---|---|---|---|---|
| 1 | The built binary speaks version 20 | Only source was read | Start `serve-native MODEL auto auto`; read the first 16 bytes of stdout | Bytes `53 50 4c 48 14 00`, then type `0a 01` (Warming) or `00 01` (Ready) |
| 2 | Behaviour on a version mismatch | No run | After Ready, write a StatusRequest frame with header version 19 | Either an Error frame class 3 with code `unsupported_version` or none; then process exit code 76; record stderr |
| 3 | Status JSON schema 8: nested contents and optional keys | Nested writers not read | After Ready, send StatusRequest (correlationId 1); save the StatusJson payload | `schema_version` is 8; record every key path and type; repeat with a request in flight and after ReleaseRequest |
| 4 | Mask bit layout matches between producer and engine | `llguidance` layout is outside the repo | Send a constrained request; answer MaskRequest with a row that sets only bit (t mod 32) of word (t / 32) for one token t | Tokens event carries t. A different token or `invalid_mask_response` means the layout is wrong |
| 5 | Order of PixelsRequest and Start; re-request on resume | Read in source, not observed; resume path not read in full | Send a request with one image span and answer PixelsRequest | PixelsRequest arrives before Start; a second identical request (cached image) gets no PixelsRequest |
| 6 | Pixel staging limit value and error | `pixelStagingBytes` not located | Send requests whose uncached images exceed a growing byte total | The byte count in the `limit_exceeded` message |
| 7 | Exactly one terminal frame per request on every path | One test name read | For each of: normal end, Cancel, Stop, deadline, mask timeout, invalid pixels, record all frames per request id | One Done or one request-class Error, never both, nothing after it |
| 8 | Cancel latency during a long prefill | No run | Send a long prompt, send Cancel 1 s after Start, time the Done | Microseconds from Cancel write to Done reason 2 |
| 9 | Exit codes and shutdown paths | Read, not observed | Three runs: close stdin; send SIGTERM from the parent with `SPLASH_ENGINE_STOPPED_BY_PARENT=1`; send SIGTERM from another process with it set | Exit 0 in the first two within 15 s; no exit in the third while the parent lives |
| 10 | StartFailed on a refused start | Read, not observed | Start with `MAX_MEMORY_BYTES` set to 1048576; start with a missing model directory | A StartFailed frame with kind 3 or 4, and kind 6 with exit 65; stderr report precedes the frame |
| 11 | Warming frames on this Mac and time to Ready | Source comments disagree (56 s in Protocol.hpp L304-314, 118 s in server/protocol.py L431) | Time from spawn to Ready on first start after build and on a second start | Warming step counts and both durations |
| 12 | Ready values for the baseline model | Depends on model and plan | Read Ready after a default start | maxConcurrentRequests (expected 4), maxContextTokens, vision, vocabularySize, maskRows, stop tokens |
| 13 | Cost of the process hop per token | Cannot be read | Record stdout write-to-read latency per Tokens frame with a harness timestamping reads, against Done's decodeMicros | Per-batch overhead in microseconds and tokens per batch |
| 14 | GpuShare out of range is fatal | Read, not observed | Send GpuShare percent 49 | Engine closes; exit 76 |
| 15 | Engine stderr never carries token ids or text | Not every log site read | Run one request with a marker token sequence; capture stderr at default settings | No token ids and no decoded text in stderr |
| 16 | No in-process load anywhere in upstream's server (D2) | Whole-tree search not done | Run upstream's server and list its loaded images and children (`vmmap` or `ps`) | One `splash` child process; no engine dylib in the Python process |
| 17 | Whether this Mac takes the Apple7/8 path | Depends on the host brand string | `sysctl -n machdep.cpu.brand_string` on the target Mac | Matches `Apple M[12]` or not |
| 18 | `invalid_request` retryable flag; argument parsing errors | Code paths not read | Send a request with a token id at or above vocabularySize; start with an unknown option | Error retryable byte; exit 64 and a StartFailed kind 5 |

## 14. The uncomfortable finding

The protocol has no negotiation and no compatibility window, and it moved from 18 to 20 in one upstream commit six days before the pin. That commit did not add a field. It changed the shape of a request: pixels moved from inline bytes to an engine-driven pull with a new event and a new frame.

Consequences for the plan:
- "A new engine release is a binary swap" (plan lines 170 and 213) holds only while `kProtocolVersion` is unchanged. Any bump makes the old `splash-protocol` fail on the first frame. Each engine pin needs a matching `splash-protocol` release, and the two must ship together.
- The gateway is not a pass-through. It sits inside the generation loop: it must answer MaskRequest within 5 s and PixelsRequest before a request can start, for every constrained or image request, at engine speed.
- Upstream's restart logic is spread across `runtime.py`, `backend.py` and `supervision.py` (about 4,300 lines in total, not all of it restart logic), and the first two changed heavily after version 18. FR-ENG-3 summarises it in one sentence that does not match it (Section 15).
- Upstream's quarantine is keyed by request content and its cache salt is client-chosen. Upstream has no tenant concept at this boundary. Tenant isolation is entirely new work on the Rust side; nothing in the engine or the Python server provides it.

## 15. Differences from the plan

Recorded here for `docs/discovery/verification.md`, which this task does not edit.

| Plan text | Source | Mark |
|---|---|---|
| FR-ENG-3 (line 462): immediate restart on first failure, delayed restart on a repeat within 60 seconds, stop after a third | Immediate on the first; then 5, 10, 20, 40, 60 s; stop at the sixth short-lived failure in a row; 60 s of serving resets the streak; memory start failures do not count; four start-failure kinds never relaunch; re-run-only failures relaunch at once | **read** [server/supervision.py L186-205; server/backend.py L708-741] |
| FR-ENG-2 message list | Omits MaskRequest and MaskResponse, PixelsRequest and ImagePixels, GpuShare, Stop, ReleaseRequest, Warming, StartFailed and PromptProgress | **read** [Protocol.hpp L33-54] |
| Lines 170 and 213: engine upgrade is a binary swap | True only at an unchanged protocol version; the version is an exact-match compiled constant | **read** [Protocol.cpp L1280-1303] |
| Hard rule: every engine request carries a server-derived tenant cache salt | The wire has one 128-bit salt field and upstream fills it from the client value alone. The rule can be met by the Rust side computing the field; nothing upstream does it | **read** [server/request_fields.py L111-123] |
| Earlier engine-protocol.md: version 18, inline pixels, 64 image spans | Version 20, pulled pixels, 1024 spans | **read** [Section 12] |

## 16. Phase 0 outcome for the open items and D2 (2026-12-19)

- D2 is confirmed by reading: upstream's server starts the engine as a child process on pipes, and a whole-tree search finds no in-process engine load (`docs/discovery/verification.md`). `docs/discovery/inprocess-feasibility.md` finds the in-process path needs an upstream change. D2 is not confirmed by a run.
- Travis decided on 2026-12-19 that the upstream Python server is not run. It is the only existing client of the frame protocol, so the open items in section 13 that need a running engine stay unverified in Phase 0. They move to Phase 1, where the Rust engine client is the first thing able to check them.
- Measured today without a protocol client: the built binary loads Qwen4-35B-A3B in 4-bit and 6-bit form on this Mac (`docs/discovery/baseline.md`).
