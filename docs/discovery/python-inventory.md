# Python inventory: `server/` and `install/`

Phase 0, step 3 of `docs/splash-rs-architecture-spec-plan.md`. OpenSpec change `p0-python-inventory`, tasks 1.1 to 1.3.

Source: `vendor/splash` at commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55` (submodule of `GQAdonis/splash`, branch `m1-1.8.2`). Written 2026-12-19. This replaces the 2026-12-18 version, which was written from an older, unpinned copy.

Method: reading only. Nothing was built or run: no `make`, no engine, no server, no test, no Python script. Git read commands were used for the file list, line counts and the fork comparison.

## Why this matters

The plan keeps the native engine and replaces the Python. This document lists what the Python does, so that no job is missed when the Rust crates are written. It also says, for four jobs, whether the work is done in Python or in the engine, because the Rust port replaces only the Python.

### Labels

- **read**: read in the source at the pinned commit. The file and the line or function are named.
- **unverified**: not confirmed. The check it needs is named.
- **proposal**: a suggestion for RustySplash, not a fact about the engine.

Every line number refers to the pinned commit. A line count is `wc -l` of the file at that commit.

## 1. Headline findings

1. **The fork changed four Python files, not only native code.** `server/runtime.py`, `server/serve_options.py`, `server/server.py` and `install/families.py` differ from upstream 1.8.2: 301 lines added, 7 removed. The changes add six engine flags for M1 and M2 Macs and a relaunch rule that rewrites the engine command after a macOS display-stall abort. **read** (Section 5).
2. **The engine boundary is a child process on stdin and stdout pipes.** `server/runtime.py` line 722 calls `subprocess.Popen` with `stdin`, `stdout` and `stderr` all `PIPE`. `runtime/main.mm` line 331 constructs `engine::FdTransport transport(STDIN_FILENO, STDOUT_FILENO)`. **read**
3. **The protocol version is 20, not 18.** `server/protocol.py` line 19: `PROTOCOL_VERSION = 20`. `runtime/engine/Protocol.hpp` line 21: `kProtocolVersion = 20`. Header 16 bytes, status schema 8 on both sides. **read** `docs/discovery/engine-protocol.md` still says 18.
4. **Image pixels are no longer sent with the request.** A request carries image spans only. The engine asks for pixels with `PIXELS_REQUEST` (0x010B) and the server answers with one `IMAGE_PIXELS` frame (0x0008) per image (`server/protocol.py` lines 284 to 290, 409, 531; `server/runtime.py` `_submit_pixels`, line 1811). **read** The old document did not list these frames, nor `GPU_SHARE` (0x0007). Whether version 18 had them is **unverified** (needs the older source).
5. **Sampling is in the engine.** Python validates the fields, fills family defaults and draws a seed. **read** (Section 3).
6. **Tokenization and detokenization are in Python**, through the Hugging Face `tokenizers` package. The engine has no tokenizer. **read** (Section 3).
7. **Grammar masks are computed in Python**, through `llguidance` 1.8.0, on a worker pool, in answer to the engine's `MASK_REQUEST` events (`server/constraints.py` `TokenConstraint`, line 24; `server/runtime.py` `_submit_mask`, line 1748). **read**
8. **Image resizing is in Python (Pillow). Normalization and the vision tower are in the engine.** **read** (Section 3).
9. **Weight conversion is not in Python.** Python reads headers and derives small JSON files. The engine converts weights as it loads them. **read** (Section 3).
10. **The installer runs the engine as one-shot commands**: `device-check`, `families`, `model-check`, `vision-check`. These are part of the engine contract beside `serve-native` (`runtime/main.mm` `main`, lines 535 to 552). **read**
11. **The inventory is 52 files and 32,358 lines.** The old document counted 51 files and 30,193 lines. `install/components.py` is new. **read**

## 2. Size

| Area | Files | Lines |
|---|---|---|
| `server/*.py` | 33 | 20,879 |
| `server/dialects/*.py` | 5 | 2,740 |
| `install/*.py` | 14 | 8,739 |
| **Total** | 52 | 32,358 |

The counts include the two empty `__init__.py` files. **read** (`git ls-tree -r HEAD -- server install`, then `wc -l`).

Largest files: `install/upstream.py` 2,072; `server/runtime.py` 2,044; `server/backend.py` 1,986; `server/server.py` 1,862; `server/protocol.py` 1,857; `server/tool_schema.py` 1,666; `server/serve_options.py` 1,487; `install/hub.py` 1,431.

Non-Python files in the two trees: `install/requirements.txt`, `install/suggested-models.tsv`, `install/completions/` (4 files), `server/chat.html`, `server/favicon.svg`, `server/chat-assets/` (5 files). **read**

Third-party packages imported by the two trees: `tokenizers`, `transformers`, `jinja2`, `llguidance`, `numpy`, `PIL`, `pypdfium2`, `jsonschema`, `referencing`, `rpds`, `attrs`, `regex`, `cryptography`, `huggingface_hub`, `httpx`, `socksio`, `filelock`, `safetensors`, `yaml`. **read** (import statements). `install/requirements.txt` pins 42 packages, among them `tokenizers==0.22.2`, `transformers==5.15.1`, `llguidance==1.8.0`, `Jinja2==3.1.6`, `Pillow==13.0.0`, `numpy==2.5.2`, `pypdfium2==5.13.0`, `jsonschema==4.26.0`, `safetensors==0.8.0`, `huggingface_hub==1.28.0`, `hf-xet==1.6.0`, `cryptography==50.0.1`. **read**

The `splash` shell script accepts Python 3.12, 3.13 or 3.14 and executes `install/launcher.py`. **read** (`splash`, lines 15 to 21).

## 3. Where the four jobs happen

The spec asks for a named file and function for each of tokenization, sampling, image preprocessing and weight conversion, or "not found".

### 3.1 Tokenization: Python

| What | File and function | Label |
|---|---|---|
| Tokenizer load | `server/server.py` `main`, lines 1677 to 1685: `transformers.AutoTokenizer.from_pretrained(model_root / "tokenizer", local_files_only=True, trust_remote_code=False)` | **read** |
| Prompt encoding | `server/tokenization.py` `PromptTokenizer.encode`, line 278, called from `server/frontend.py` line 862. Uses the `tokenizers` backend (`backend_tokenizer`, line 180; `encode_batch`, line 269) | **read** |
| Quoted special tokens | `PromptTokenizer.quote`, line 230: a special token that a client only quotes is marked so that it encodes as plain text (class docstring, line 131) | **read** |
| Token reuse | Same class: up to `CAPACITY = 16` cached prompts, reused at message boundaries, kept apart by cache salt (docstring and line 168) | **read** |
| Streaming detokenization | `server/backend.py` `CallbackStreamer`, line 259: `tokenizers.decoders.DecodeStream(skip_special_tokens=True)`, lines 299 and 439; full `decode` calls at lines 471, 537 and 547 | **read** |
| Tokenizer contract checks | `server/constraints.py` `validate_tokenizer`, line 162, and `check_capabilities`, line 215: tags and stop texts must each encode as one token and match the engine's Ready | **read** |
| Tokenizer for a GGUF model | `install/gguf.py` `tokenizer_files`, line 245: builds `tokenizer/tokenizer.json` and `tokenizer/chat_template.jinja` from GGUF metadata (lines 370 to 372) | **read** |
| Engine side | Not found. A search of `runtime/` for "tokenizer" finds two comments in `runtime/model/GgufFile.cpp` (lines 85 and 112) and no encoder or decoder. The engine's Ready reports `vocabulary_size` and `stop_token_ids` only (`server/protocol.py` `ReadyEvent`, line 441) | **read** (search); absence of a tokenizer in every engine file is by search, not by reading each file |

The engine receives and returns token ids. The Rust port must do all text-to-token and token-to-text work.

### 3.2 Sampling: engine

| What | File and function | Label |
|---|---|---|
| Token selection | `runtime/ops/Sampling.hpp` (`SamplingPolicy`, `SamplingPenalties`), `runtime/ops/Sampling.cpp`, and the Metal kernels in `runtime/metal/kernels/decode/sampling.metal` (`decode_sample_first_rows`, `decode_sample_mass_sharded`, `decode_sample_vocabulary_search`, `decode_sample_vocabulary_draw`, `decode_sample_penalize`, `decode_sample_exclude`) | **read** (headers, kernel names and the kernel file's opening comment; kernel bodies not read) |
| Order of filters | min-p, then top-k, then top-p; greedy at temperature 0, min-p 1 or top-k 1 (`Sampling.hpp`, comment on `SamplingPolicy`) | **read** |
| Wire fields | `server/protocol.py` `SamplingParameters`, line 259: temperature, top_p, top_k, presence_penalty, frequency_penalty, repetition_penalty, min_p. `seed` is a separate 64-bit request field (line 341) | **read** |
| Python: validation | `server/protocol.py` lines 999 to 1008; `server/request_fields.py` `sampling_refusal`, line 68, and `generation`, line 85 | **read** |
| Python: defaults | `install/families.py` `SamplingDefaults`, line 36, per family (lines 49 to 58); merged with `--sampling-default` in `server/server.py` `_sampling_defaults`, line 1339 | **read** |
| Python: seed | `server/frontend.py` lines 1140 to 1149: a missing seed or `-1` becomes `secrets.randbits(64)` | **read** |
| Python: scoring | `server/dialects/scoring.py` `softmax`, line 128, runs on the option logits the engine returns for score-only requests. It is not token sampling | **read** |

Python has no sampler. The Rust port needs validation, defaults and seed drawing.

### 3.3 Image preprocessing: Python resizes, engine normalizes

| What | File and function | Label |
|---|---|---|
| Decode | `server/images.py` `_open`, line 193: Pillow, formats JPEG, PNG, WEBP, GIF (line 58), with source pixel, byte and JPEG scan limits (lines 41 to 57) | **read** |
| Orientation | `_upright`, line 236: `ImageOps.exif_transpose` | **read** |
| Qwen path | `prepare`, line 266: alpha composited on white, `smart_resize` (line 137) to a grid of 32-pixel cells (`PATCH = 16`, `MERGE = 2`), `Image.Resampling.BICUBIC` (line 286), `tobytes()` as uint8 RGB | **read** |
| Inkling path | `prepare_inkling`, line 364: 20-pixel patches, `Image.Resampling.BILINEAR` (line 388), padded to the grid; `composite_on_checkerboard`, line 338, uses `numpy` | **read** |
| Pixel budget | `MIN_PIXELS = 65_536`, `MAX_PIXELS = 4_194_304` (lines 33 and 35) | **read** |
| Digest | `_digest`, line 256: SHA-256 of grid size and pixels, first 16 bytes, sent as two 64-bit words | **read** |
| Cache | `ImageCache`, line 434 | **read** |
| PDF pages | `server/documents.py` `render_pages`, line 109 (imports `pypdfium2` at line 110), worker supervised by `server/document_worker.py` | **read** for the two files' roles; which function the worker process runs was not traced, **unverified** (read `document_worker.main`, line 301) |
| Engine: normalization | Qwen: `runtime/metal/kernels/shared/vision.metal` line 64, `pixel * (1 / 127.5) - 1`. Inkling: `runtime/ops/InklingVision.hpp` line 14 states the same formula. A GGUF projector whose `clip.vision.image_mean` or `image_std` is not 0.5 is refused (`runtime/model/VisionLoader.cpp` lines 132 to 137) | **read** |
| Engine: vision tower | `runtime/ops/Vision.cpp`, `runtime/ops/InklingVision.cpp`; input is uint8 RGB pixels in the tower's patches (`runtime/ops/Vision.hpp` line 142) | **read** (header comments) |

The Rust port must reproduce decode, orientation, compositing and resize. The digest covers the resized pixels, so any pixel difference from Pillow also changes the digest.

### 3.4 Weight conversion: engine, at load

| What | File and function | Label |
|---|---|---|
| Python reads headers only | `install/gguf.py`, module docstring line 1: "Read GGUF metadata without mapping or decoding any weight tensors". `derived_files`, line 233, and `model_config`, line 383, write `config.json` and tokenizer files from metadata | **read** |
| Python checks a component | `install/components.py` `_check_weights`, line 127: `safetensors.safe_open`, tensor names and dtypes only; the comment says matrices are not materialized | **read** |
| Python patches a download | `install/delta.py` `update`, line 44: rebuilds a changed weight file from a cached copy plus HTTP ranges, and keeps it only if its SHA-256 equals the one the Hub lists (module docstring). This reproduces the publisher's file; it does not change format | **read** |
| Python: a converter | Not found. No file in `server/` or `install/` writes tensor data in another format. `numpy` is used for checkerboard compositing and through `llguidance.numpy` for masks only | **read** (search of both trees for `safetensors`, `numpy`, `convert`, `quantiz`) |
| Engine: target weights | `runtime/model/GgufPreparation.hpp` (repack through Metal staging buffers), `runtime/metal/GgufRepackPipelines.hpp` (pipelines `gguf_repack`, and `gguf_repack_apple7_8` on Apple7), `runtime/model/WeightImages.hpp` (`ImagePlan`, `ImageWriter`) | **read** (header comments) |
| Engine: `--weights original\|auto` | `server/serve_options.py` line 839: `auto` loads BF16 and F16 projections, experts and output head as Q8_0; passed to the engine as `--weights` | **read** |
| Engine: vision tower | `runtime/model/VisionPreparation.hpp`: BF16 copied; F32 and F16 converted only when every value is exactly a BF16, else the load fails; some Q8_0 projections kept as Q8_0 | **read** |
| Prepared copies on disk | `runtime/LegacyWeightCache.hpp` says Splash 1.1 kept prepared weights in `~/Library/Caches/Splash/weights` and that no later version reads or writes them. `runtime/model/ModelDescriptor.hpp` lines 216 to 219 say `vision-check` writes the tower's image once and frees it | **read** (comments). Whether the pinned engine writes any prepared weight file to disk elsewhere is **unverified** (trace `ImagePlan.write` callers and the cache directories) |

The Rust port needs the GGUF header reader, the derived JSON files, the safetensors header check and the delta update. It needs no tensor conversion.

## 4. Module inventory

Columns: lines at the pinned commit; third-party imports; whether the module runs or talks to the engine; a Rust home. The Rust home column is a **proposal**. Everything else in the tables is **read**: from the module docstring, its import statements and the named symbols. Function bodies were read only where a line number is given.

### 4.1 `server/` (38 files)

| Module | Lines | Responsibility | Third-party | Engine | Rust home |
|---|---|---|---|---|---|
| `protocol.py` | 1,857 | Frame codec for the engine pipe: 16-byte header, client frames (request, cancel, mask response, status request, release request, stop, GPU share, image pixels) and engine events (ready, start, tokens, mask request, done, error, status JSON, prompt progress, start failed, warming, pixels request). Validates sampling fields before they are sent. | stdlib | yes | `splash-protocol` |
| `runtime.py` | 2,044 | `MultiplexedRuntime`: spawns the engine (`subprocess.Popen`, line 722), reader thread, request multiplexing, pending limit, mask worker pool, pixel upload on request, failure and relaunch. Fork adds `command_after_failure`. | stdlib | yes | `splash-engine` |
| `backend.py` | 1,986 | `NativeBackend`: submission, cancellation, recovery and completion ownership; refits jobs to a relaunched engine's context. `CallbackStreamer`: streaming detokenization and stop strings. | `tokenizers` | yes | `splash-engine` (lifecycle), `splash-chat` (stream decode) |
| `supervision.py` | 250 | Failure, stop and relaunch thresholds derived from the engine's supervision budgets; restart policy; quarantine of requests that keep failing the engine. | stdlib | yes | `splash-engine` |
| `crash_trace.py` | 398 | Bounded ring of recent frames per engine generation; CLI that replays a trace against an engine process. | stdlib | yes | `splash-engine`, CLI subcommand |
| `serve_record.py` | 162 | Writes `<runtime>/serve-PORT.json`, the start and recovery record the desktop app follows. | stdlib | no | `rustysplashd` |
| `server.py` | 1,862 | HTTP route table and handlers on `http.server`; process startup; builds the `serve-native` argv (`_native_command`, line 1364); loads the tokenizer; signals, descriptor limit. Fork adds the prefill-bound relaunch policy. | `transformers` (lazy) | yes | `splash-api`, `rustysplashd` |
| `connections.py` | 557 | Ingress bounds: connection slots and threads, admitted requests, request body bytes, closing of answered connections. | stdlib | no | `splash-api` / `splash-net` layers |
| `http_security.py` | 141 | Host authority check, browser origin check, optional API key check (`hmac.compare_digest`, line 34). | stdlib | no | `splash-auth`, `splash-api` |
| `origins.py` | 64 | Parses authorities, origins and `--allowed-origin` values. | stdlib | no | `splash-api` |
| `unix_socket.py` | 102 | UNIX socket listener with a `PATH.lock` ownership lock. | stdlib | no | `splash-net` |
| `errors.py` | 193 | API error types and retry statuses (503; 529 for `/v1/systemone`). | stdlib | no | `splash-api` |
| `frontend.py` | 1,204 | `Frontend`: request preparation. Normalizes messages, renders the template, tokenizes, finds head and prompt boundaries, reads generation options (seed, thinking budget), prepares images and PDFs, builds the `Job`. | `jinja2` | no | `splash-chat` |
| `request_fields.py` | 123 | Fields every API reads alike: sampling (`sampling_refusal`, `generation`), `priority`, `cache_salt` (hashed to 16 bytes, line 121). | stdlib | no | `splash-chat` |
| `chat_messages.py` | 282 | Message normalization that every API's request reaches. | stdlib | no | `splash-chat` |
| `chat_format.py` | 402 | Per-family chat format: think tags, tool-call layout, stop texts, message boundary token, reasoning efforts. Stdlib only so the installer can import it. | stdlib | no | `splash-chat` (shared with `splash-models`) |
| `chat_templates.py` | 1,169 | Chooses templates at startup; probes each for a later system message and patches the ones that reject or drop it (Jinja2 AST and two extensions); renders. | `jinja2`, `tokenizers`, `transformers` | no | `splash-chat` |
| `tokenization.py` | 393 | `PromptTokenizer`: prompt encoding with quoted special tokens kept as plain text, and per-salt token reuse at message boundaries. | `tokenizers` | no | `splash-chat` |
| `tool_schema.py` | 1,666 | Normalizes tool and response-format JSON Schemas, decides what can be enforced, builds llguidance (Lark) grammars (`tool_grammar`, `json_grammar`). | `llguidance`, `jsonschema` | no | `splash-chat` |
| `schema_validation.py` | 595 | JSON Schema validation with bounded regular expressions and bounded work; uses `regex._regex_core` internals. | `jsonschema`, `regex`, `referencing`, `rpds`, `attrs` | no | `splash-chat` |
| `constraints.py` | 356 | Tokenizer contract checks (`validate_tokenizer`, `check_capabilities`) and token masks (`TokenConstraint`, `ConstraintFactory`). | `llguidance`, `numpy` (through `llguidance.numpy`) | answers mask requests | `splash-chat` |
| `output.py` | 1,194 | Incremental output parsing: `ReasoningSplitter`, `StreamingToolCallProjector`, `StopSearch`, `hold_partial`, `BlockSequencer`, final answer validation. | `jsonschema`, `referencing` | no | `splash-chat` |
| `images.py` | 487 | Image decode and resize to patch-aligned uint8 RGB, digest, byte-budgeted `ImageCache`. | `Pillow`, `numpy` | supplies pixel frames | `splash-chat` |
| `documents.py` | 314 | PDF to page text plus page images for the vision prompt path; page, pixel and byte caps; cache. | `pypdfium2` | no | `splash-chat` |
| `document_worker.py` | 335 | Starts and supervises the PDF worker: a disposable process under `/usr/bin/sandbox-exec` with rlimits, an empty environment (`env={}`, line 223), 30 s and 1 GiB budgets. | stdlib (the PDFium import is in `documents.py`, line 110) | no | `splash-chat` (child process) |
| `serve_options.py` | 1,487 | Every `splash serve` flag: check, help, default, and how it passes to the server and the engine argv. Fork adds six Apple7/8-only flags and `apple7_or_8()`. | stdlib | builds engine argv | `bins/`, `rustysplashd` config |
| `thinking.py` | 103 | Encrypts hidden reasoning as a Fernet signature clients carry between turns; key file in the data directory. | `cryptography` | no | `splash-chat` / `splash-api` |
| `metrics.py` | 450 | Usage, metrics and Prometheus text rendering. | stdlib | no | `splash-api` |
| `latency.py` | 110 | Fixed-size latency histograms. | stdlib | no | `splash-api` |
| `diagnostics.py` | 427 | Console diagnostics on one writer; engine stderr relay; no request-body logging (docstring). | stdlib | no | `tracing` |
| `json_codec.py` | 83 | Strict JSON (depth 128) and compact UTF-8 encoding. | stdlib | no | `serde_json` plus limits |
| `lru.py` | 83 | Byte-budgeted LRU cache. | stdlib | no | small helper |
| `dialects/__init__.py` | 14 | Names the four API modules and the handler contract. | stdlib | no | `splash-api` |
| `dialects/openai.py` | 252 | Chat Completions and text completions: routes, answers, SSE chunks. | stdlib | no | `splash-api` |
| `dialects/responses.py` | 926 | Responses API, stored responses, conversion to Chat, SSE events. | stdlib | no | `splash-api` |
| `dialects/anthropic.py` | 806 | Messages API, `count_tokens`, conversion to Chat, thinking blocks, error shape. | stdlib | no | `splash-api` |
| `dialects/scoring.py` | 742 | `/v1/judgments` and `/v1/systemone`: finite-option scoring from raw final-position logits the engine returns (score-only requests); `softmax` (line 128) runs in Python on those logits. | stdlib | no | `splash-api` |
| `__init__.py` | 0 | Empty. | none | no | none |

HTTP routes at the pinned commit (`server/server.py` `ROUTES`, lines 1045 to 1091): `GET /health`, `/ready`, `/status`, `/metrics`, `/v1/models`; `POST /v1/chat/completions`, `/v1/chat/completions/count_tokens`, `/v1/completions`, `/v1/responses`, `/v1/messages`, `/v1/messages/count_tokens`, `/tokenize`, `/apply-template`, `/v1/judgments`, `/v1/systemone`, `/v1/memory/release`, `/v1/gpu-share`; `GET` and `DELETE` on the stored-response path pattern (`dialects.responses.RESPONSE_PATH`); `GET` on the single-model path pattern (`_MODEL_PATH`); the chat page at `/`, `/index.html`, `/favicon.ico` and `/chat-assets/*`. `HEAD` is served by the `GET` route (`find_route`, line 1094). **read**

### 4.2 `install/` (14 files)

| Module | Lines | Responsibility | Third-party | Engine | Rust home |
|---|---|---|---|---|---|
| `launcher.py` | 1,018 | Entry of the `splash` shell script: `serve` and the coding-client commands; serve lock, port checks, serve record, in a source checkout runs the build under a lock (`_ensure_runtime`, line 194), runs `device-check` (line 227), then executes the server. | stdlib | yes | `bins/` (`rustysplash`) |
| `models.py` | 628 | Shared installer code and CLI (`component`, `prepare`, `verify`, `link`, `remove`); selection parsing and links; `run_engine` (line 107), the helper for one-shot engine commands. | stdlib | yes | `splash-models` |
| `upstream.py` | 2,072 | Installs an upstream target and its draft as an assembly: picks GGUF variant, split parts, projector, draft; runs `model-check` (lines 558, 1659) and `vision-check` (line 695); follows new Hub commits. | stdlib; imports `server.chat_templates` | yes | `splash-models` |
| `hub.py` | 1,431 | Hugging Face Hub and cache: snapshots, pins as `refs/splash/...`, pin owners, garbage collection, macOS system proxy, JSON progress for the app. | `huggingface_hub`, `httpx`, `socksio`, `filelock` | no | `splash-models` |
| `delta.py` | 303 | Rebuilds a changed GGUF or safetensors file from the cached copy plus HTTP ranges for changed tensors; accepts the result only if its SHA-256 matches the Hub's; APFS clone through `ctypes`. | `filelock` | no | `splash-models` |
| `assembly.py` | 570 | Content-addressed assembly directories (`models/.resolved/<sha256>`): links, `model.json` record, verify, garbage collection. | stdlib | no | `splash-models` |
| `components.py` | 305 | Standalone components (DFlash2 draft, PEFT LoRA) fetched or passed as local folders; checks safetensors headers only (`_check_weights`, line 127). Not in the old document. | `safetensors`, `huggingface_hub`, `filelock` | no | `splash-models` |
| `gguf.py` | 845 | Reads GGUF metadata without touching tensors; derives `config.json`, `tokenizer.json` and the chat template file from it (`derived_files`, `tokenizer_files`, `model_config`). | `tokenizers` | no | `splash-models` |
| `families.py` | 280 | Model families, drafts, chat format, image format and sampling defaults; reports per-family option support (runs `families`, line 271). | stdlib | yes | `splash-models` |
| `local.py` | 497 | `prepare_local_model`: prepares a model from files already on the Mac (GGUF or MLX, draft, mmproj, LoRA). | stdlib | indirect (through `upstream`) | `splash-models`, `splash-core` API |
| `cached.py` | 167 | Installs models the Hugging Face cache already holds whole; the desktop app runs it at launch. | stdlib | no | `splash-models` |
| `clients.py` | 581 | Launches coding clients (claude, opencode, codex, hermes, pi) against the local server with their config files. | `yaml` (lazy) | no | `bins/` (`rustysplash`) |
| `paths.py` | 42 | Program files versus per-user data directory; `SPLASH_DATA_DIR`. | stdlib | no | shared paths module |
| `__init__.py` | 0 | Empty. | none | no | none |

### 4.3 Engine commands the Python runs

| Command | Caller | Label |
|---|---|---|
| `serve-native MODEL_DIRECTORY MAX_CONTEXT\|auto MAX_MEMORY_BYTES\|auto [MAX_CACHE_DISK_BYTES] [flags]` | `server/server.py` `_native_command`, line 1364; started by `server/runtime.py` line 722 | **read** |
| `device-check` | `install/launcher.py` line 227 | **read** |
| `families` | `install/families.py` line 271 | **read** |
| `model-check` | `install/upstream.py` `_model_check`, line 558, and line 1659 | **read** |
| `vision-check` | `install/upstream.py` line 695 | **read** |

All four one-shot commands go through `install/models.py` `run_engine`, line 107: `subprocess.run([engine, *arguments], capture_output=True, text=True)`. An exit status of `EX_USAGE` is reported as an engine too old for the check. **read**

`server/crash_trace.py` also starts an engine process to replay a trace (line 261). **read**

## 5. Python differences between upstream 1.8.2 and the pinned commit

### What `dc47951` is

Checked in `/Volumes/T7/Projects/references/splash` with `git log`, `git describe`, `git tag --contains` and `git merge-base`:

- `dc47951c3e2b778f3acae00dfd598eaa1be59c1b`, author Jian Chen, 2026-12-14, subject "Add the 1.8.2 release notes and name oQh in the README". **read**
- It is the tip of `origin/main` of the `GQAdonis/splash` fork. **read**
- It is the second parent of `cb8244af`, "Merge upstream 1.8.2 into the Apple7/8 port", and the merge base of itself and `4e1b206`. **read**
- The checkout has no tag named `1.8.2`. Its plain tags stop at `1.2.1`; `git describe` gives `1.2.1-877-gdc47951c`. The only tag that contains it is `1.8.2-m1`. **read**

So `dc47951` is the upstream commit the fork merged as 1.8.2. That it is the exact commit upstream tagged or released as 1.8.2 is **unverified** (compare with the `1.8.2` tag of `incoai/splash`; this checkout has no remote for it).

### What differs

`git diff --stat dc47951 4e1b206 -- server install`:

```
 install/families.py     |   2 +-
 server/runtime.py       |  35 +++++++++-
 server/serve_options.py | 182 +++++++++++++++++++++++++++++++++++++++++++++++-
 server/server.py        |  89 ++++++++++++++++++++++-
 4 files changed, 301 insertions(+), 7 deletions(-)
```

The Python is not identical. Four of the 52 files differ. No Python file was added or removed in the two trees (52 `.py` files at both commits). The other 48 are byte-identical, including `server/protocol.py`, so upstream 1.8.2 also speaks protocol version 20. **read**

| File | Change | Label |
|---|---|---|
| `server/serve_options.py` (+181, -1) | `apple7_or_8()`, line 626: reads `sysctl -n machdep.cpu.brand_string` and matches `Apple M[12]`. `ServeOption` gains `apple7_or_8_only` and `available()`. Six flags exist only on those Macs: `--contended-prefill-rows`, `--prefill-mode bounded\|full`, `--prefill-bound-ms` (env `SPLASH_PREFILL_BOUND_MS`), `--prefill-bound-scope buffer\|command` (env `SPLASH_PREFILL_BOUND_SCOPE`), `--ane-ffn-share`, `--ane-ffn-minimum-rows`. New parsers and one new cross-check (`--ane-ffn-minimum-rows` needs `--ane-ffn-share`). On other Macs the flags are not registered and not passed on | **read** |
| `server/server.py` (+87, -2) | `_native_command` takes `prefill_bound_ms` and `prefill_bound_scope` and adds `--ane-ffn-share`, `--ane-ffn-minimum-rows`, `--prefill-mode`, `--prefill-bound-ms`, `--prefill-bound-scope` to the engine argv. New `_shorter_prefill_after_display_stall`, line 1409: when an engine failure message contains `ImpactingInteractivity`, the first such failure switches the bound's scope from `buffer` to `command`; each later one halves the bound, down to 500 ms. `main` installs it only when `apple7_or_8()` is true | **read** |
| `server/runtime.py` (+32, -3) | `MultiplexedRuntime.command_after_failure` hook and `_replace_command_after`, line 1864: after an engine that reached Ready fails, the hook may replace the command of every later launch. `_launch_command`, line 703, prefers the replaced command | **read** |
| `install/families.py` (+1, -1) | `option_report` skips options that are not `available()` | **read** |

The engine's usage text lists the same M1 and M2 flags only when `metal::hostUsesApple7Or8()` is true (`runtime/main.mm`, `printUsage`, line 146). **read**

The target Mac is an M1 Max. Its brand string should match `Apple M[12]`, which would make every one of these paths active there. **unverified** (run `sysctl -n machdep.cpu.brand_string` on the target Mac).

Outside the two trees, the same diff also changes 12 Python files under `dev/tests/` and two tools, `dev/tools/check_architecture.py` and `dev/tools/package_app.py`. **read** (`git diff --name-status dc47951 4e1b206 -- '*.py'`).

## 6. Python outside `server/` and `install/`

Out of this inventory. One note: the pinned tree holds 171 more Python files, in `dev/tests` (135), `dev/tools` (20), `dev/benchmarks` (9), `app/Tests` (6) and `dev/__init__.py`. **read** A plain `make` runs `python3 dev/tools/build_config.py record` around each compile step and `dev/tools/build_identity.py` for the build identity (`Makefile` lines 19, 216, 231, 234, 398, 480; `docs/decisions/0001-toolchain.md`). **read** So building the engine needs a Python 3 even after the product has none. The `preflight` target, not `all`, imports `server.server` (`Makefile` lines 180 to 187). **read**

## 7. Risks for the Rust port

1. **Fork-only server behavior.** The relaunch rule in Section 5 exists only in the fork's Python. A Rust supervisor that copies upstream's restart policy would miss it. On an M1 or M2 Mac the engine argv also differs from upstream's. **read** for the code; how often the display-stall abort happens on the target Mac is **unverified** (needs a long-context run on the M1 Max).
2. **Image pixel parity.** The engine receives resized uint8 RGB and a digest of those bytes. A Rust resampler that differs from Pillow's BICUBIC or BILINEAR by one value changes the vision input and the digest. **read** for the mechanism; the size of the difference for any Rust crate is **unverified** (byte-compare on fixture images at the phase boundary).
3. **Template patching.** `server/chat_templates.py` parses templates with Jinja2, walks the AST (`_message_loops`, `_rejections`, `_skips`, lines 1086 to 1157), uses two extensions (`_Generation`, `_TagNumbers`) and rewrites source (`_patch`, line 939). **read** Whether a Rust template engine can do the same, and renders these templates identically, is **unverified**.
4. **Tokenizer loading without `transformers`.** The server loads through `AutoTokenizer`, which reads more than `tokenizer.json`. Which parts of that Splash depends on is **unverified** (read `validate_tokenizer`, `added_tokens` and `ChatTemplates.__init__` in full, then compare token ids against reference transcripts).
5. **llguidance behavior.** Python pins 1.8.0 and copies the matcher per tree branch because a rollback fix "is in no release" (`server/constraints.py` lines 65 to 67, 83, 126). **read** Whether a newer Rust crate release has the fix, and gives the same masks, is **unverified**.
6. **Bounded regular expressions.** `server/schema_validation.py` imports `regex._regex_core`, a private module, to bound patterns (line 23). **read** The Rust equivalent of those bounds is **unverified**.
7. **Hub and Xet downloads.** `install/hub.py` uses `huggingface_hub` with `hf-xet` pinned in the requirements. **read** Whether a Rust Hub client downloads Xet-backed files is **unverified**.
8. **Desktop app contracts.** The Swift app calls `install/launcher.py`, `install/models.py` (`component`, `prepare`, `remove`), `install/local.py`, `install/cached.py` and `install/families.py`, and reads `install/suggested-models.tsv`, `serve-PORT.lock` and `serve-PORT.json` (`app/Sources/Splash/Runtime.swift` lines 33 to 161, 401 to 429). **read** These matter only while the Swift app is used.
9. **The request path has three Python hot spots**: prompt encoding, mask computation and stream decoding all run per request or per step in Python threads. **read** for where they run; their cost on the target Mac is **unverified** (baseline run, change `p0-baseline`).

## 8. The uncomfortable finding

The plan's premise is "keep the engine unchanged, replace all the Python". On the Mac this project targets, part of the fork's M1 support is in the Python. The M1 port added six engine flags, their validation, and a restart rule that reacts to macOS aborting a prefill command by relaunching the engine with a tighter bound. All of it sits in `server/serve_options.py`, `server/server.py` and `server/runtime.py`, which the plan deletes.

Three consequences:

- "Parity with upstream" is the wrong bar on this Mac. Reference transcripts and the baseline have to come from the fork's Python server, and the Rust server has to reproduce fork behavior that upstream does not have.
- The fork's Python will keep changing with the engine. Each engine update now needs a Python diff review as well as a protocol version check. The fork has already moved 301 lines since 1.8.2.
- The existing `docs/discovery/engine-protocol.md` describes protocol version 18. The pinned engine speaks 20 and moves image pixels in separate frames. That document needs the same redo this one got (OpenSpec change `p0-engine-protocol`).

## 9. Open questions from the old version, answered

| Question | Answer | Label |
|---|---|---|
| Exact engine argv for `model-check` and `vision-check` | `model-check mlx-affine none\|safetensors CONFIG [SHARDS] [DRAFT_CONFIG]`; `model-check gguf none\|gguf CONFIG GGUF_HEADERS [DRAFT_CONFIG]`; `vision-check mlx-affine\|gguf safetensors\|gguf CONFIG ROOT [headers]` (`runtime/main.mm` `printUsage`, lines 146 to 172; `checkModel`, line 443; `checkVision`, line 494). `model-check` prints one JSON object: `family`, `vision_prefixes`, and with headers `quantizable_weights`, `weight_bytes` and `memory_budget_bytes`. `vision-check` prints nothing on success. Python builds the same argv (`install/upstream.py` lines 558 to 563 and 691 to 695) | **read** |
| Does `serve-native` use only stdin and stdout, or extra descriptors? | Only stdin and stdout carry frames. `FdTransport` is constructed once, with `STDIN_FILENO` and `STDOUT_FILENO` (`runtime/main.mm` line 331). Its two `pipe()` calls are internal: loop wake and reader stop (`runtime/engine/FdTransport.cpp` lines 60 and 151). Image pixels travel as `IMAGE_PIXELS` frames on stdin. Python passes no extra descriptors to the engine (`server/runtime.py` line 722). Engine stderr is a third pipe, relayed as diagnostics | **read** |
| Can the engine tokenize? | No tokenizer was found in `runtime/`. Ready carries the vocabulary size, mask rows and stop token ids, not a vocabulary (`server/protocol.py` `ReadyEvent`, line 441). Python is the only tokenizer | **read** (search of `runtime/`; see Section 3.1 for the limit of that search) |
| Crate versions quoted in the old version | Not checked. The old version's crate names and version numbers were removed from this document. `versions.toml` in this repository pins none of them | **unverified** (check crates.io and record pins in `versions.toml` at workspace init; owner: rust-architect) |

## 10. Still unverified

| Item | Check it needs |
|---|---|
| `dc47951` is exactly upstream's released 1.8.2 | Compare with the `1.8.2` tag of `incoai/splash` |
| The M1 Max matches `apple7_or_8()` | `sysctl -n machdep.cpu.brand_string` on the target Mac |
| No engine file tokenizes | Read `runtime/engine/NativeRuntime.cpp` and `runtime/model/Model.hpp` request types in full |
| The engine writes no prepared weight file to disk | Trace `ImagePlan.write` callers and the cache directories in `runtime/engine/CacheDirectory.cpp` |
| Which function the PDF worker process runs | Read `server/document_worker.py` `main`, line 301, and `_start`, line 212 |
| Frames 0x0007, 0x0008 and 0x010B were absent in protocol 18 | Needs the older source copy |
| Pixel parity of any Rust resampler with Pillow | Byte-compare on fixture images at the phase boundary |
| Rust replacements for `AutoTokenizer`, Jinja2 AST patching, llguidance 1.8.0, bounded `regex`, `huggingface_hub` with Xet | Per-library checks when each crate is chosen; none was looked up for this document |
| Cost of the Python hot spots on the target Mac | Baseline run (`p0-baseline`) |
| Module responsibilities beyond docstrings and named symbols | Function bodies were read only where this document gives a line number |
