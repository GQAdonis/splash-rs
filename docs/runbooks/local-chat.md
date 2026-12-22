# Run Chat Completions on one Mac

**Phase 2a · planned.** These instructions come from the source. The commands,
client behavior, limits and worker isolation still need verification at B4.
Keep the gateway on loopback. Any local process can call it without credentials.

## Start the server

Use an Apple-silicon Mac with the pinned Splash engine and its Metal libraries
together. The [reviewed installation](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixture-manifest.json)
pairs `mlx-community/Qwen4-35B-A3B-4bit` with `incoai/Qwen4-35B-A3B-DFlash2`.
Point `engine.model` at the installed directory containing `model.json`,
`tokenizer/`, target, draft and vision files. Keep the matching processor
and template. Allow enough open file descriptors on macOS for 96 active HTTP
connections plus closing sockets, the listener, engine pipes and worker processes.

For final schema validation, place `rustysplash-validation-worker` beside
the host executable as a regular executable file from the same build.
The supervisor starts a confined child through `/usr/bin/sandbox-exec`.
For PDFs, build the host and `rustysplash-document-worker` together.
Both must use the same RSP2 protocol.

Copy the [YAML example](../../bins/rustysplashd/rustysplashd.example.yaml)
to a private `local.yaml`. Set `home` to a private directory, `engine.binary`
to the executable beside `splash.metallib`, and `engine.model` to the model
directory. Use absolute paths. One Managed owner runs the engine per home.

1. Inspect the effective settings with `rustysplashd --config local.yaml --print-config`.
   This requires the model setting and exits before starting the service.
2. Start `rustysplashd --config local.yaml` or `rustysplash serve --config local.yaml`.
   The default address is `http://127.0.0.1:8080`. During loading, `GET /health`
   can return 200 while `GET /ready` returns 503. Wait for readiness to return 200.
3. Use `rustysplash status --config local.yaml` from another terminal. It uses
   Attach and the same home. Closing an attached client leaves the owner running.
4. To stop or change settings, send the owner SIGINT or SIGTERM and wait for
   shutdown. SIGHUP also stops the service. A second signal forces cleanup.
   If shutdown is uncertain, confirm the owner and child have exited before
   restarting. Leave the discovery record and install salt intact.

## Set limits

Settings apply in increasing priority from defaults to YAML (`--config` or
`RUSTYSPLASH_CONFIG`), environment and flags. Dots below indicate nested YAML.

| YAML key | Default | Environment | Flag |
| --- | ---: | --- | --- |
| `server.body_limit_bytes` | 134217728 | `RUSTYSPLASH_SERVER_BODY_LIMIT_BYTES` | `--server-body-limit-bytes` |
| `server.request_timeout_seconds` | 600 | `RUSTYSPLASH_SERVER_REQUEST_TIMEOUT_SECONDS` | `--server-request-timeout-seconds` |
| `pattern_match_timeout_us` | 50000 | `RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US` | `--pattern-match-timeout-us` |
| `pattern_cpu_budget_us` | 10000000 | `RUSTYSPLASH_PATTERN_CPU_BUDGET_US` | `--pattern-cpu-budget-us` |

Use positive integers. The server timeout accepts up to 4,294,967,295 seconds.
For final answer validation, the pattern settings limit elapsed time per search
and total CPU time on the matching thread, respectively. Both use microseconds.
Each pattern default is also its maximum. A flag can raise a lower YAML value
within that maximum. Invalid settings cause exit 2 before bind.
Either pattern key in a chat request causes HTTP 400 `unsupported_field`.

The `ingress` section of `--print-config` is read-only. It shows the aggregate
byte limit, generation and connection slots, idle timeout and upload rate.
The gateway reserves the declared body length before upload. The default
cap is 128 MiB per body. Shared input capacity is the larger of 512 MiB and
twice the cap. A 320 MiB cap therefore allows 640 MiB in aggregate. Decoded
requests can still hold capacity for schemas, stop sequences and expanded
media until the last consumer releases them.

Uploads expire after 30 seconds without progress or 30 seconds plus the
declared length divided by 512 KiB/s, whichever comes first. A 1 MiB upload
gets at most 32 seconds. A 5-second server deadline cuts that to 5 seconds.
The request deadline covers upload through generation. A positive client
`timeout` in seconds can only shorten it once the body has been read.
Each request holds one of 32 generation slots through response delivery.
Read promptly. A blocked write can time out after 30 seconds. The 64 additional
connection slots leave room for controls. The engine's pending limit (64 by
default) is separate.

## Send and consume a turn

Use a native HTTP/1.1 client, one request per connection. Read `GET /v1/models`
without credentials. Use the single `data[0].id` as `model` and check
`context_length`. Send `POST /v1/chat/completions` with `messages` containing
at least one user turn. Use one choice (`n: 1`). `max_completion_tokens` takes
precedence over `max_tokens`. Responses and Anthropic Messages are planned.

- For a complete response, read `choices[0].message`, `finish_reason` on the
  choice, and top-level `usage`, `metrics` and `timings`.
- For server-sent events, set `stream: true`. The first delta carries the
  assistant role and empty content. Collect subsequent deltas until the finish
  chunk with timings. Set `stream_options.include_usage: true` to receive
  usage and metrics next with empty `choices`, then `[DONE]`. Null
  `include_usage` means false. Null `stream_options` is invalid even without streaming.
- **An HTTP 200 stream can fail.** An `error` event followed by `[DONE]`
  means failure. Discard partial output on error or premature disconnect.
  Never execute an unfinished function call.

Keep visible `content` separate from `reasoning_content` and `tool_calls`.
Use `enable_thinking` to override `reasoning_effort` and `preserve_thinking`
for prior reasoning. For function tools, use `tool_choice` with `auto`, `none`,
`required` or a declared function. Set `parallel_tool_calls: false` for at
most one call. Assemble argument fragments by index, validate the complete
arguments before execution and replay each result under its original
`tool_call_id` after the assistant's calls.

For structured output use `response_format.type` of `json_object` or
`json_schema`. Keep schemas local and at most 64 levels deep. Strict response
schemas reject unsupported assertions. Best-effort schemas and strict tools
can omit constraints. Leave `ignore_eos` off for constrained generation.
Only natural answers get final schema validation. A token limit, explicit
stop or tool call bypasses it. Validate the result before using it.

Prompt and completion counts sum to `usage.total_tokens`. Cached tokens
(`usage.prompt_tokens_details.cached_tokens`, also `timings.cache_n`) and
`usage.completion_tokens_details.reasoning_tokens` are already included.
`timings.draft_n` and `draft_n_accepted` appear only with draft activity.
When coalescing hides the first native token batch, `predicted_per_second`
and `stream_tokens_per_second` can be absent. Do not substitute zero.

## Send inline media

Use user or tool content parts with the vision model. Send base64 image
data URLs in `image_url.url` or base64 PDFs in `file.file_data` (raw or
prefixed with `data:application/pdf;base64,`). No remote fetches, file paths,
`file_url`, `file_id`, Office documents or OCR.

- JPEG, PNG, WebP and GIF have a 32 MiB file limit and a maximum aspect
  ratio of 200 to 1. Source pixels are capped at 33,554,432, or 67,108,864
  for JPEG. JPEG allows at most 100 scans, with source pixels multiplied by
  scan count capped at 3,355,443,200. Rust decodes large JPEGs at full size
  before resizing. Upstream
  requests a reduced decode, so memory use and pixels can differ.
- PDFs share 64 pages and 64 MiB for decoded files plus prepared pages per
  request. Each document allows 1,000,000 extracted characters and 32 MiB
  of prepared text and image URLs. Each page contributes text then an image
  of at most 1,048,576 pixels. Xberg uses the MediaBox and rounds DPI down.
  Cropping and fractional scaling can change the result. Pages count toward
  the 1,024-image limit and consume model context.
- Place the matching `rustysplash-document-worker` executable beside the host
  as a regular file. macOS must allow `/usr/bin/sandbox-exec`, `/bin/ps` and
  `/usr/bin/top`. One document runs at a time under a 30-second wall limit,
  a 1 GiB memory budget and a 64 MiB output limit. Memory sampling can miss
  short peaks. Never run an unrestricted parser as a fallback.

## Recover from a rejection

| Symptom | Action |
| --- | --- |
| 400 framing or invalid JSON | Send exactly one positive `Content-Length`, no `Transfer-Encoding` and at most 128 nested JSON containers. |
| 400 `unsupported_field` | Remove the named field. Omit legacy `functions` and `function_call`, top-level `reasoning` and `thinking`, `return_progress`, `priority`, `cache_salt`, audio, log probabilities and logit bias. |
| 400 `context_length_exceeded` | Compare `prompt_tokens` and `limit`. Shorten history or remove pages to leave room for output. |
| 403 | Use the published IP and no `Origin`. Keep `127.0.0.1` in `server.allowed_hosts`. Only `localhost` and `[::1]` may also be listed. |
| 404 `model_not_found` | Read the model list again and use its exact ID. |
| 408 or 504 `request_timeout` | Reduce upload size for 408. For 504 check the overall deadline and reduce work. |
| 413 or 415 | For 413 shrink the encoded body. For 415 use one `application/json` or `application/*+json` content type and omit `Content-Encoding` or set it once to `identity`. |
| 500 `output_validation_failed` | Discard the result. Check the validation worker, sandbox availability, schema constraints and effective pattern budgets. |
| 503 `document_unavailable` | Restore the worker, sandbox and measurement prerequisites before submitting another PDF. |
| 503 `frontend_overloaded` | Drain readers, close abandoned connections and reduce concurrency. Respect `Retry-After`. Confirm readiness before sending fresh work. |

For engine failures inspect `error.code`, `engine_code` and `retryable` when
present. Wait for readiness during `engine_recovering`. For `engine_failed`,
stop the owner and resolve the startup failure before restarting. Reconcile
any tool side effects before repeating a turn. Log only IDs, sizes, timings
and counts. Keep messages, replies, arguments and error text out of logs.
