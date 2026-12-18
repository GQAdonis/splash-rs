# Python inventory: `server/` and `install/`

Phase 0, step 3 of `docs/splash-rs-architecture-spec-plan.md`.
Source read: the uploaded upstream copy at `splash/` (project files), 2026-12-18. Read-only; nothing upstream was changed.

## Why this matters

The plan keeps the native engine and replaces everything Python. Before anyone writes a Rust crate, we need to know exactly which jobs the Python does, which of them touch the engine, and which ones are performance- or correctness-critical (tokenization, grammar masks, image pixels) versus plumbing (HTTP, files, Hub downloads). This document answers that, module by module, and proposes a Rust home for each job.

### Evidence labels used here

- **[R]** Read in the source during this inventory (file and symbol named).
- **[G]** A guess or inference from names, docstrings or partial reading. Verify before depending on it.
- **[P]** A proposal for splash-rs, not a fact about upstream.

## 1. Headline findings

1. **The engine boundary is a child process on stdin/stdout pipes.** `server/runtime.py` starts `splash serve-native MODEL_ROOT ...` with `subprocess.Popen(stdin=PIPE, stdout=PIPE)` and multiplexes requests over one binary frame stream. **[R]** This settles plan item 3.1 [V]: D2 (supervised child process) stands; no C ABI is needed for Tiers 1 and 2.
2. **The wire protocol is versioned and pinned.** `server/protocol.py`: `PROTOCOL_VERSION = 18`, 16-byte frame header (magic, version, type, payload length), `STATUS_SCHEMA_VERSION = 8`. Golden bytes live in `dev/tests/engine/protocol_golden.txt`; the engine side is `runtime/engine/Protocol.cpp` and `FdTransport.cpp`. **[R]** `splash-protocol` should be differentially checked against that golden file.
3. **Sampling is entirely in the engine.** The request frame carries `SamplingParameters` (temperature, top_p, top_k, presence/frequency/repetition penalty, min_p), a seed, an `IGNORE_END_OF_SEQUENCE` flag and a thinking budget. Python only validates and fills family defaults (`install/families.py SamplingDefaults`, `server/request_fields.py`). **[R]** Nothing to port but validation.
4. **Tokenization and detokenization are in Python**, using Hugging Face `tokenizers` (Rust underneath). Prompt encoding (`server/tokenization.py PromptTokenizer`) and streaming decode (`server/backend.py`, `tokenizers.decoders.DecodeStream`). **[R]** The Rust `tokenizers` crate is the same code, so parity risk is low.
5. **Grammar constraints are computed in Python but by Rust code.** `server/constraints.py` drives `llguidance` 1.8.0 (Python bindings over the Rust crate). The engine asks for masks with a `MASK_REQUEST` event, including a speculative-decode token tree; Python answers with a `MASK_RESPONSE` of bitmask words plus grammar-forced tokens. **[R]** In Rust this becomes a direct `llguidance` + `toktrie_hf_tokenizers` dependency, removing a Python thread pool from the decode hot path. Likely a latency win for constrained requests **[G]**.
6. **Image preprocessing is in Python (Pillow); normalization and vision inference are in the engine.** `server/images.py` decodes JPEG/PNG/WEBP/GIF, applies EXIF orientation, resizes (bicubic for Qwen's grid, bilinear plus padding for Inkling 2), and ships uint8 RGB with a 128-bit content digest per image span. **[R]** This is the highest pixel-parity risk in the port (Section 5).
7. **Chat templates use Jinja2 plus AST surgery.** `server/chat_templates.py` probes every template at startup and patches templates that reject or drop a later system message by rewriting the offending construct, using Jinja2's parser, node walking and two custom extensions (`{% generation %}`, tag numbering). **[R]** `minijinja` covers rendering; the patching step is the hard part (Section 5).
8. **PDFs are rendered with PDFium in a sandboxed subprocess** (`sandbox-exec` profile, rlimits on CPU, memory, file size; 30 s and 1 GiB budgets). **[R]** `pdfium-render` covers PDFium; the sandbox wrapper must be rebuilt.
9. **The installer also calls the engine**, as one-shot subcommands: `device-check`, `families`, `model-check`, `vision-check`. **[R]** These are part of the engine contract alongside `serve-native`.
10. **Weight conversion is not in Python.** Python reads GGUF headers and derives `config.json` and `tokenizer.json` from GGUF metadata (`install/gguf.py`); tensor validation and preparation belong to the engine's source adapters (`upstream.py` docstring). **[R]** for the split; **[G]** that no Python path ever rewrites tensor data, except `install/delta.py`, which patches changed byte ranges of a downloaded file (not a format conversion).
11. **Plan Section 3.3 needs small corrections.** There is no `server/judgments.py`; scoring lives in `server/dialects/scoring.py` (`/v1/judgments`, `/v1/systemone`). Per-API code lives in `server/dialects/` (openai, responses, anthropic, scoring). Modules the plan omits: `images.py`, `tokenization.py`, `chat_templates.py`, `tool_schema.py`, `schema_validation.py`, `thinking.py`, `crash_trace.py`, `supervision.py`, `documents.py`/`document_worker.py`, `install/gguf.py`, `install/delta.py`, `install/clients.py`. **[R]**

## 2. Size

| Area | Files | Lines |
|---|---|---|
| `server/*.py` | 33 | 19,819 |
| `server/dialects/*.py` | 5 | 2,721 |
| `install/*.py` | 13 | 7,653 |
| **Total** | 51 | 30,193 |

Largest: `install/upstream.py` 1,777; `server/backend.py` 1,875; `server/runtime.py` 1,752; `server/protocol.py` 1,742; `server/server.py` 1,731; `server/tool_schema.py` 1,562; `install/hub.py` 1,368. Line counts from `wc -l`. **[R]**

## 3. Where the five critical jobs happen

| Job | Where | How | Engine's part | Rust home **[P]** |
|---|---|---|---|---|
| **Tokenization** (prompt) | `server/tokenization.py` `PromptTokenizer` | HF `tokenizers`. Added/special tokens count only where the chat template wrote them; any a client quotes are "marked" so they encode as plain text (prompt-injection defense). Caches up to 16 prompts per cache salt and reuses tokens at message boundaries (13.8K-token prompt: 9.9 ms to 0.30 ms, per code comment). Tokenizer loaded via `transformers.AutoTokenizer` (`server/server.py`, `chat_templates.py`). **[R]** | Receives token ids only | `splash-chat::tokenize` on `tokenizers` crate. Replace `AutoTokenizer` with `Tokenizer::from_file(tokenizer.json)` plus `tokenizer_config.json` parsing. |
| **Detokenization** (streaming) | `server/backend.py` `CallbackStreamer` | `DecodeStream(skip_special_tokens=True)` per run, fallback to full decode on "Invalid prefix", divergence check at end, trailing U+FFFD trimmed. Visible tags (think/tool tags) emitted separately. **[R]** | Sends `TOKENS` events | `tokenizers::DecodeStream` (exists in the Rust crate **[G]** on current version). |
| **Sampling** | Engine | Python validates fields and applies per-family defaults. **[R]** | All sampling, penalties, seed, stop tokens, thinking-budget enforcement | `splash-chat::options` (validation only). |
| **Image preprocessing** | `server/images.py`, `server/documents.py` | Pillow decode, EXIF upright, alpha composite (white, or checkerboard for Inkling), `smart_resize` into 32-px grid (16-px patch, 2x2 merge) with BICUBIC; Inkling 2: 20-px patches, BILINEAR then pad. Pixel budget 65,536..4,194,304. Digest per image; byte-budgeted LRU reuse across chat history. Max image spans per request from `protocol.MAX_IMAGE_SPANS`. **[R]** | Normalization and vision tower | `splash-chat::images` on `image` (decode) + `fast_image_resize` or a hand port of Pillow's resampler for bit-parity **[G]**. |
| **Grammar constraints** | `server/tool_schema.py` (schemas to Lark grammars), `server/constraints.py` (matcher, masks), `server/schema_validation.py` (final answer validation) | `llguidance` `LLMatcher`, `fill_next_token_bitmask`, `compute_ff_tokens`, deep copies per tree branch (avoids rollback because of llguidance issue #390 in 1.8.0). Masks computed on a thread pool (`runtime.py` `_mask_executor`). Tool-call and `response_format` grammars generated as Lark with regex helpers. **[R]** | Requests masks per decode/verify step, applies them, accepts forced tokens | `splash-chat::constraints` on `llguidance` crate 1.11.0 and `toktrie_hf_tokenizers` 1.11.0 (crates.io, 2026-12-17). Check whether #390 is fixed in 1.11 before keeping the copy-per-branch workaround. |
| **Output parsing** | `server/output.py` (+ `chat_format.py`, `thinking.py`) | `ReasoningSplitter` (think blocks), `StreamingToolCallProjector` (family tool-call layouts: Qwen XML, GLM args, Inkling 2 JSON) into OpenAI argument deltas, `StopSearch` (KMP-style stop strings), `hold_partial` (withhold possible tag prefixes), `BlockSequencer`, final JSON-schema validation of answers, spelled-tag marking. **[R]** | Ends on stop tokens; Python sends `STOP` frame when a client stop string matches | `splash-chat::output`. Pure logic; port directly. |

## 4. Module inventory

Dependencies listed are third-party only. "Engine" means the module touches the frame protocol or runs the engine binary.

### 4.1 `server/`: engine boundary

| Module | Responsibility | Deps | Engine | Rust home **[P]** |
|---|---|---|---|---|
| `protocol.py` (1,742) | Frame codec: request, cancel, stop, mask response, status, release; events ready, warming, start, prompt progress, tokens, mask request, done, error, status JSON, start failed. Image spans, thinking budget, flags, priorities. | stdlib | Yes | `splash-protocol` |
| `runtime.py` (1,752) | Spawns `serve-native`, reader thread, multiplexing, pending limit, mask worker pool, cancellation, process lifecycle. | stdlib | Yes | `splash-engine` |
| `backend.py` (1,875) | Request submission, completion ownership, recovery after engine failure, refitting jobs to a relaunched engine's context, detokenizing stream, stop handling, mask provider glue, usage. | `tokenizers` | Yes | `splash-engine` (lifecycle) + `splash-chat` (stream decode) |
| `supervision.py` (250) | Failure thresholds from engine supervision budgets, restart policy, quarantine of requests that repeatedly crash the engine. | stdlib | Yes | `splash-engine::supervise` |
| `crash_trace.py` (398) | Bounded ring of recent frames per engine generation; CLI to replay a trace against an engine. | stdlib | Yes | `splash-engine::trace` + `splash` CLI subcommand |
| `serve_record.py` (162) | Writes `<runtime>/serve-PORT.json` start/recovery record the desktop app follows. | stdlib | No | `splashd` (plan's discovery record) |

### 4.2 `server/`: HTTP and APIs

| Module | Responsibility | Deps | Rust home **[P]** |
|---|---|---|---|
| `server.py` (1,731) | Route table (`/health`, `/ready`, `/status`, `/metrics`, `/v1/models`, chat, completions, responses, messages, count_tokens, `/tokenize`, `/apply-template`, `/v1/judgments`, `/v1/systemone`, `/v1/memory/release`, built-in chat page), startup, signal handling, fd limit, app-PID watch. Uses `http.server`. | `transformers` (tokenizer load) | `splash-api` (Axum) + `splashd` |
| `connections.py` (541) | Connection slots, body size and upload-time bounds, 503 on overload. | stdlib | `splash-api` Tower layers |
| `http_security.py` (141), `origins.py` (64) | Host/authority check, CORS origin policy, constant-time API key check (`Authorization` and `x-api-key`). | stdlib | `splash-auth` / `splash-api` |
| `unix_socket.py` (102) | Listen on a UNIX socket with a lock file for ownership. | stdlib | `splash-net` |
| `errors.py` (183) | Error types, retry statuses (503; 529 for systemone). | stdlib | `splash-api::errors` |
| `frontend.py` (1,213) | Request preparation: normalize messages, render template, head/prompt token boundaries, reasoning effort, generation options, images and PDFs, building the `Job`. | `jinja2` | `splash-chat::prepare` |
| `request_fields.py` (123) | Shared field validation (sampling, priority, `cache_salt` hashed to 128 bits, seed, logit_bias refused unless empty). | stdlib | `splash-chat::options` |
| `chat_messages.py` (270) | Message normalization across APIs. | stdlib | `splash-chat` |
| `dialects/openai.py` (239) | Chat and text completions, SSE chunks. | none | `splash-api::openai` |
| `dialects/responses.py` (903) | Responses API, stored responses (in-memory LRU `ResponseStore`), get/delete. | none | `splash-api::responses`; store moves to the per-tenant store (plan D5) |
| `dialects/anthropic.py` (823) | Messages API, count_tokens, thinking blocks, tool results and references. | none | `splash-api::anthropic` |
| `dialects/scoring.py` (742) | Finite-option scoring: renders a fixed prompt, reads raw final-position logits at single-token answer slots (score-only request frames). | none | `splash-api::scoring` |
| `metrics.py` (447), `latency.py` (110) | Usage, Prometheus text, latency histograms. | none | `metrics` + exporter |
| `diagnostics.py` (421) | Single console writer thread, engine stderr relay, status lines. | none | `tracing` |
| `json_codec.py` (83), `lru.py` (83) | Strict JSON (depth 128, no NaN, escape U+2028/2029), byte-budgeted LRU. | none | `serde_json` + small helpers; `lru` or custom byte-budget cache |
| `thinking.py` (103) | Encrypts hidden reasoning as a Fernet signature clients carry between turns; key file in the data directory, shared by servers of the same user. | `cryptography` | `fernet` crate 0.2.2 (`rustcrypto` feature) to keep existing signatures readable. Note MPL-2.0 license **[G]** acceptable. |

### 4.3 `server/`: chat layer

| Module | Responsibility | Deps | Rust home **[P]** |
|---|---|---|---|
| `chat_format.py` (402) | Per-family format: think tags, tool-call syntax (`QWEN_XML`, `GLM_ARGS`, `INKLING2_JSON`), stop texts, message boundary token, reasoning efforts. Stdlib only so the installer can import it. | stdlib | `splash-chat::format` (shared with `splash-models`) |
| `chat_templates.py` (1,171) | Template choice at startup, later-system-message probe and patch, rendering with sandboxed Jinja2 extensions, LRU of renders. | `jinja2`, `transformers` | `splash-chat::templates` on `minijinja` 3.1 (+ `minijinja-contrib` pycompat **[G]**) |
| `tokenization.py` (393) | See Section 3. | `tokenizers` | `splash-chat::tokenize` |
| `tool_schema.py` (1,562) | Normalizes tool and response-format JSON Schemas, decides what can be enforced, builds Lark grammars for tool output. | `llguidance`, `jsonschema` | `splash-chat::tools` |
| `schema_validation.py` (595) | JSON Schema validation with bounded regex and bounded work (uses the `regex` module's internals to cap patterns). | `jsonschema`, `regex`, `referencing`, `rpds`, `attrs` | `jsonschema` crate 0.66 (its regex engines are linear or bounded **[G]**); verify keyword parity |
| `constraints.py` (356) | See Section 3. Also `validate_tokenizer` and `check_capabilities` before/after engine start. | `llguidance`, `numpy` | `splash-chat::constraints` |
| `output.py` (1,194) | See Section 3. | `jsonschema` | `splash-chat::output` |
| `images.py` (460) | See Section 3. | `Pillow`, `numpy` | `splash-chat::images` |
| `documents.py` (314), `document_worker.py` (335) | PDF to page text plus page images (one image span per page), 64 MiB / page and pixel caps, cache; worker runs in `sandbox-exec` with rlimits and no environment. | `pypdfium2` | `splash-chat::documents` on `pdfium-render` 0.9.7, in a child process of `splashd` under the same sandbox profile |
| `serve_options.py` (1,243) | Every `splash serve` flag: check, help, default, how it passes to the engine argv. | stdlib | `bins/splash` + `splashd` config (`clap`) |

### 4.4 `install/`

| Module | Responsibility | Deps | Engine | Rust home **[P]** |
|---|---|---|---|---|
| `launcher.py` (874) | `splash serve` / `splash prepare` / agent commands; serve lock, port checks, serve record, runs `device-check`, execs the server. Entry from the `splash` shell script (needs Python 3.12–3.14). | stdlib | Yes (`device-check`) | `bins/splash` |
| `models.py` (568) | Selection parsing (`OWNER/REPO[:VARIANT]`), selection links, installation lock, `run_engine` helper for one-shot engine checks, `remove` command. | stdlib | Yes | `splash-models` |
| `upstream.py` (1,777) | Choose target, GGUF variant, split parts, vision projector, draft (DFlash2); runs `model-check` and `vision-check`; publishes assemblies; follows new Hub commits. | none heavy | Yes | `splash-models::upstream` |
| `hub.py` (1,368) | Hub cache, snapshots, pins via `refs/splash/...` refs, owner records, garbage collection, macOS system proxy, progress JSON for the app. | `huggingface_hub`, `hf_xet`, `httpx`, `filelock` | No | `splash-models::hub` on `hf-hub` 1.0 **[G]** plus own pin/GC logic. Xet-backed repos: verify `hf-hub` support; else HTTPS resolve path only. |
| `delta.py` (305) | Update a changed GGUF/safetensors file by fetching only changed tensor byte ranges, cloning the old copy (APFS clone via `ctypes`). | `httpx`, `filelock` | No | `splash-models::delta` (`reqwest` ranges, `clonefile(2)` via `libc`) |
| `assembly.py` (519) | Content-addressed assembly dirs (`models/.resolved/<sha256>`), links to snapshot files, derived metadata, verify, hold, GC. | stdlib | No | `splash-models::assembly` |
| `gguf.py` (876) | Read GGUF headers without touching tensors; derive `config.json` and a `tokenizer.json` from GGUF vocab/merges using tokenizer profiles; vision config for projectors. File's own SHA-256 keys derived metadata. | `tokenizers` | No | `splash-models::gguf` (hand parser or `gguf` crate **[G]**) + `tokenizers` builders. Note: changing the adapter hash invalidates derived metadata once. |
| `families.py` (220) | Model families, their drafts, chat format and sampling defaults; reports per-family option support to the app (runs `families`). | none | Yes | `splash-models::families` |
| `local.py` (356) | Public `prepare_local_model` for local GGUF/MLX dirs, draft, mmproj. | none | Indirect | `splash-models::local` + `splash-core` API |
| `cached.py` (167) | Install models already whole in the HF cache; run by the app at launch. | none | No | `splash-models::cached` |
| `clients.py` (581) | Launch coding agents (Claude Code, opencode, Codex, Hermes, pi) against the local server with config files. | `yaml` | No | `bins/splash agent` (`serde_yaml`) |
| `paths.py` (42) | Program vs per-user data dirs, `SPLASH_DATA_DIR`. | stdlib | No | shared `splash-paths` module in `splash-models` |
| `suggested-models.tsv`, `completions/` | Data for the app and shell completion. | n/a | No | keep as data; regenerate completions from `clap` |

## 5. Risks for the Rust port

1. **Image pixel parity. [G] high.** The engine receives resized uint8 RGB. Rust resamplers do not match Pillow's BICUBIC/BILINEAR bit for bit, which changes vision tokens slightly and breaks digest-based cache reuse across upstream/splash-rs comparisons. Mitigation: port Pillow's two resample kernels (they are small), and verify with byte-compare on a fixture set in the differential scenarios.
2. **Template patching. [R] that it exists; [G] effort.** `chat_templates.py` uses Jinja2 AST (`nodes.For`, `nodes.If`, `elif_`), a token-stream extension to map nodes to source spans, and rewrites source. `minijinja`'s AST is behind `unstable_machinery`. Options: use that feature, or do span-based text patching on templates rendered once at install time and stored in the assembly. Also confirm `minijinja` renders the Qwen/GLM/Inkling templates identically to Jinja2 (`loopcontrols`, `tojson`, `raise_exception`, `{% generation %}`).
3. **llguidance version jump.** Python pins 1.8.0; crate is 1.11.0. Grammar output and mask behavior should be compared, and the #390 workaround either kept or removed with evidence.
4. **Tokenizer loading without `transformers`.** `AutoTokenizer` also reads `tokenizer_config.json` (chat template, added tokens, BOS/EOS). The Rust side must reproduce what Splash actually uses from it. GGUF models get a derived `tokenizer.json`, which simplifies this.
5. **Hub/Xet coverage.** Splash pins `huggingface_hub` 1.28 with `hf-xet`. Whether `hf-hub` 1.0 downloads Xet-backed files is not verified. **[G]**
6. **App contracts.** The Swift app calls `install/launcher.py`, `install/cached.py`, `install/families.py`, `install/models.py remove`, and reads `install/paths.py` conventions, `serve-PORT.json` and `suggested-models.tsv` (`app/Sources/Splash/Runtime.swift`, `AppState.swift`, `Installer.swift`). **[R]** Until the Tauri app replaces it, the Rust CLI must keep these outputs if the Swift app is used at all.
7. **Python is imported by the build.** Root `Makefile` line 187 imports `server.server` as a check. **[R]** Per plan D7 we do not change upstream's build; splash-rs builds the engine target only.

## 6. Proposed Phase 1 cut (from this inventory) [P]

Phase 1 in the plan needs: `protocol.py`, `runtime.py`, the lifecycle half of `backend.py`, `supervision.py`, `tokenization.py`, `chat_templates.py` (render only, no patching yet), the plain-text half of `output.py` (`ReasoningSplitter`, `StopSearch`, `hold_partial`), `request_fields.py`, `dialects/openai.py` chat, and enough of `serve_options.py` to build the engine argv. About 9,000 Python lines. Constraints, images, PDFs, tool parsing, Responses, Anthropic and scoring follow in Phase 2 as planned.

## 7. Open questions for verification

- Exact engine argv for `model-check` and `vision-check` (formats passed: `target_format`, `vision_format`, config path). Read `runtime/main.mm`. **[G]**
- Whether `serve-native` uses only stdin/stdout or also extra fds via `FdTransport` (e.g. for image pixel bytes). Python side shows only pipes. **[R]** for Python, **[G]** for engine.
- Whether the engine can tokenize itself (it reports vocabulary and stop tokens in `READY`). Python appears to be the only tokenizer. **[G]**
- Crate versions above came from crates.io on 2026-12-18; confirm at workspace init.
