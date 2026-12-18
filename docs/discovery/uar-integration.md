# RustySplash as a model provider for the Universal Agent Runtime

Status: discovery, read-only. Checked 2026-12-18 against
`Prometheus-AGS/universal-agent-runtime` at `56a489a6` (2026-12-02) and its
vendored OpenAI client `GQAdonis/liter-llm` at `0c0376b`, and against the
upstream Splash server in `splash/server` and `splash/docs`.

## Why this matters

The Universal Agent Runtime (UAR) is the first real consumer of RustySplash.
It does not link `splash-core`; it treats RustySplash as one more
OpenAI-compatible model provider, configured by URL. So the question for the
plan is narrow: which requests does UAR actually send, and which phase of
RustySplash answers every one of them correctly?

## What UAR sends

Every agent turn goes through one path: `LiterLlmDriver` calls liter-llm's
`chat_stream`, which is **streaming `POST {base_url}/chat/completions`**
(`src/llm/liter_driver.rs`). Any provider entry with a `base_url` that is not
Azure, Anthropic, Gemini, Vertex or Bedrock uses this generic OpenAI chat
adapter (`uses_generic_chat_adapter`). The non-streaming `.chat(` calls in
`orchestrator.rs` go through the same driver trait, not a second endpoint.

UAR never calls `/v1/responses` for agent turns, even though liter-llm can.
`protocol: responses` exists in the config schema but UAR's team-profile and
provider views treat it as unsupported for generic endpoints. Use
`protocol: chat`.

The only other request is a **`GET {base_url}/models` probe**
(`src/uar/settings/config_default.rs`, `probe_local_model_catalog`). It runs
when a loopback provider is made the default, with a 750 ms timeout, no
proxy, no redirects and **no `Authorization` header**. A non-2xx answer
blocks activation.

### Request body fields

| Field | When UAR sends it | Upstream Splash |
|---|---|---|
| `model`, `messages`, `stream: true` | Always | Supported. `model` must be the served ID or an alias, else 404 `model_not_found`. |
| `stream_options: {include_usage: true}` | Always | Supported (`dialects/openai.py`). |
| `tools`, `tool_choice` (`auto`, `none`, `required`, named function) | Agents with tools; `auto` is filled in whenever tools are present | Supported, grammar-constrained for forced and strict tools. |
| `parallel_tool_calls` | When the agent or `llm.parallel_tool_calls` sets it | Supported (`tool_schema.py`). |
| `max_completion_tokens` (or `max_tokens` per endpoint profile) | When the turn has an output cap | Both accepted (`frontend.py:1031`). |
| `response_format` incl. `json_schema` | Structured-output steps | Supported (`tool_schema.py`). |
| `temperature` | When the agent sets it | Supported with upstream ranges. |
| `enable_thinking: true`, `preserve_thinking: true` (top level) | Any model id containing `qwen` when reasoning is wanted (`prompt_dialect.rs`, `QwenHybrid`) | Both accepted at top level (`frontend.py:695-722`). |
| `messages[].content[]` with `image_url` as `data:image/png` or `data:image/jpeg` base64 | Vision turns | Supported; upstream accepts only `data:` URLs, which is what UAR sends. |

### Response stream fields UAR reads

- `choices[].delta.content`
- `choices[].delta.reasoning_content` (reasoning panel). UAR also strips
  inline `<think>` blocks, so either form works.
- `choices[].delta.tool_calls[]` with `index`, `id`, `function.name`,
  `function.arguments` fragments.
- `choices[].finish_reason`, where `tool_calls` (or `stop` with accumulated
  calls) ends a tool step.
- A final `usage` chunk (`prompt_tokens`, `completion_tokens`,
  `prompt_tokens_details.cached_tokens`).
- Chunk `model`, recorded as the served model. Not compared strictly.
- Retries on 429 and 5xx (`llm.max_retries`, default 3).

## Coverage against the plan

| UAR need | RustySplash plan | Gap |
|---|---|---|
| Streaming chat completions, text | Phase 1 | None |
| `GET /v1/models` | Phase 1 | Must answer **without auth on loopback**, or UAR cannot make a local RustySplash its default provider. Phase 4 auth must keep this. |
| Tools, tool_choice, parallel_tool_calls, tool-call streaming | Phase 2 | None in scope, but Phase 1 alone is not enough for agents. |
| `response_format` / JSON schema | Phase 2 (constraint compilation) | None |
| Reasoning via `enable_thinking`, `reasoning_content` | Phase 2 (reasoning controls) | None |
| Images as data URLs | Phase 2 | None |
| `stream_options.include_usage`, usage fields | Phase 2 (usage and timings) | None |
| Error shapes, 429 with `Retry-After` | Phase 2, Phase 4 admission | None |
| `/v1/responses`, `/v1/messages`, `/v1/completions`, count-tokens, tokenize | Phase 2 | **Not used by UAR.** Needed only for other agents and SDKs. |
| `/v1/embeddings` | Not planned (upstream has none) | Keep UAR's local embedding backend (fastembed default). |

**Conclusion.** Phase 2 covers everything UAR uses. UAR becomes usable for
real agent work once the chat-completions part of Phase 2 lands, before
Responses, Messages and the utility routes. Splitting Phase 2 into
2a (chat-completions parity: tools, constraints, reasoning, images, usage,
errors) and 2b (Responses, Messages, legacy completions, count-tokens,
tokenize, apply-template) would put UAR on RustySplash sooner without
dropping scope. Travis chose this split on 2026-12-18; the plan now has
Phases 2a and 2b.

## Serving model and naming

Upstream Splash serves **one model per server process**. A request naming
any other model gets 404. So RustySplash's model range across machines maps
to one provider entry per RustySplash instance, each listing the model that
instance loads:

| Machine class | Model (MLX baseline per decisions) | Suggested alias |
|---|---|---|
| 128 GB Mac Studio | Qwen4-35B-A3B, MLX 6-bit (4-bit measured) | `qwen4-35b-a3b` |
| 48-64 GB Macs | Qwen3.8-27B, MLX 4-bit | `qwen3.8-27b` |
| Smaller Macs | Qwen3.8-Flash-Next (GGUF Q2_0 or MLX 4-bit) | `qwen3.8-flash-next` |

Start each instance with `--served-model-name <alias>` (and
`--announce-served-name` so responses report the alias). **Keep `qwen` in
the alias**: UAR picks its reasoning dialect from the model name, and
without it UAR will not send `enable_thinking`.

Memory sizes for the two smaller classes are estimates; Phase 0 capacity
measurements should replace them.

## Sample UAR provider configuration

The provider id is free-form (`rustysplash` or `rusty-splash` both work); it
is not in the models.dev catalog, so `base_url` is required. `base_url`
includes `/v1`, because UAR appends `/chat/completions` and `/models`.

```yaml
llm:
  # Local agent turns can wait well past 60 s on a long first prefill.
  timeout_secs: 300

providers:
  - id: "rustysplash"                 # loopback instance on this Mac
    display_name: "RustySplash (local)"
    base_url: "http://127.0.0.1:8000/v1"
    api_key: "<rustysplash key>"       # or store it via UAR's provider credential API
    protocol: chat
    default_model: "qwen4-35b-a3b"
    enabled: true
    models:
      - id: "qwen4-35b-a3b"
        display_name: "Qwen4 35B A3B (MLX 6-bit)"
        context_window: 131072         # RustySplash 128K default cap
        supports_tools: true
        supports_reasoning: true
        supports_structured_output: true
        supports_streaming: true
        supports_vision: true          # confirm against /v1/models input_modalities

  - id: "rustysplash-studio"          # the Mac Studio over the tailnet
    display_name: "RustySplash (Mac Studio)"
    base_url: "http://<studio tailnet name>:8000/v1"
    api_key: "<rustysplash key>"
    protocol: chat
    default_model: "qwen4-35b-a3b"
    enabled: true
    models:
      - id: "qwen4-35b-a3b"
        context_window: 131072
        supports_tools: true
        supports_reasoning: true
        supports_structured_output: true
        supports_streaming: true

  - id: "rustysplash-small"           # a smaller Mac serving a lighter model
    display_name: "RustySplash (Qwen3.8 27B)"
    base_url: "http://<host>:8000/v1"
    api_key: "<rustysplash key>"
    protocol: chat
    default_model: "qwen3.8-27b"
    enabled: true
    models:
      - id: "qwen3.8-27b"
        context_window: 131072
        supports_tools: true
        supports_reasoning: true
        supports_structured_output: true
        supports_streaming: true
```

Agents then pick a primary and fallbacks by provider id:

```yaml
policy:
  provider:
    default: { provider: "rustysplash", model: "qwen4-35b-a3b" }
    fallbacks:
      - { provider: "rustysplash-studio", model: "qwen4-35b-a3b" }
```

Port 8000 and the context window are placeholders until RustySplash's
defaults are fixed. Vision support per model must be read from
`/v1/models` (`input_modalities`), not assumed.

## Open points

1. **Loopback `/v1/models` without auth.** Required by UAR's activation
   probe. Proposed rule: unauthenticated on loopback, authenticated on the
   tailnet.
2. **Timeout semantics.** Whether liter-llm's `timeout_secs` bounds the
   whole streamed response or only its start was not traced. Raising it for
   local providers is safe either way.
3. **Default-model verification.** UAR requires an explicit model
   verification receipt before a provider can become the default. How that
   receipt is produced was not traced here; it is a UAR operator step, not a
   RustySplash route.
4. **Phase 2 split** (2a / 2b above) was decided by Travis on 2026-12-18.
