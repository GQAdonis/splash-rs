## Context

Model directory (installed by upstream tooling): `tokenizer/tokenizer.json`, `tokenizer/chat_template.jinja`, `tokenizer/tokenizer_config.json`, `model.json`. Upstream logic: `server/chat_templates.py`, `server/tokenization.py`, `server/backend.py` `CallbackStreamer` (`docs/discovery/python-inventory.md` section 3).

## Goals / Non-Goals

**Goals:** Prepare prompts and decode output in Rust.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Tokenizer: the `tokenizers` crate, loaded from `tokenizer/tokenizer.json`. Template: `minijinja`, loaded from `tokenizer/chat_template.jinja`.
- The template calls `raise_exception` and uses Python-style methods such as `.get`. `minijinja` is set up with a `raise_exception` function and its Python-compatibility method callback. Which methods the Qwen4 template uses is read from the file before the code is written.
- Message text must never become a control token. The Qwen4 template's own header says a rendered flat string cannot guarantee that. So the prompt is encoded in segments: template-produced text is encoded with special tokens recognised, and each message's content is encoded with special tokens disabled. This follows upstream's `PromptTokenizer` (quoted special tokens stay plain text); the exact mechanism is read from `server/tokenization.py` first.
- Thinking: Phase 1 renders with `enable_thinking = false` and returns all decoded text as content. Reasoning controls and `reasoning_content` are Phase 2a. This is an agent choice.
- Request preparation returns prompt token ids, the generation-prompt token count and the head token count the engine's Request needs. How upstream computes `generationPromptTokens` and `headTokens` is read from `server/frontend.py` before the code is written.
- Streaming decode: a per-request decoder that takes token batches and returns only complete UTF-8 text, skipping special tokens, holding back an incomplete character until the next batch.
- Start-up check against the engine's Ready: the tokenizer's vocabulary size is not greater than Ready's (upstream's rule; the Qwen4 tokenizer holds 248077 ids and the engine declares 248320), and Ready's stop tokens exist in the vocabulary. A violation is a start error. Corrected 2026-12-19 from "equals", which the source contradicts.
- Sampling: defaults per family come from `install/families.py`; Phase 1 reads the Qwen4-35B-A3B values from that file into a constant table and validates client values with the engine's ranges (`engine-protocol.md` section 4).
- `splash-api` owns the list of refused wire fields and rejects unsupported input before chat preparation. The typed chat request carries only supported options. Neither the library nor the chat layer maintains a second list.

## Risks / Trade-offs

- Byte-identical rendering with upstream (FR-CHAT-1) cannot be checked without upstream's server. Phase 1 checks behaviour only, by owner decision.
- If `minijinja` cannot run the Qwen4 template unchanged, the fix must be in how the environment is set up, not in the template file.
- A wrong head or generation-prompt count may only cost cache reuse, or may be refused by the engine; which is unverified.
