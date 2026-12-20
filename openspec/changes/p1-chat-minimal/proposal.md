## Why

The engine takes and returns token ids. Rendering the chat template, tokenizing and detokenizing are done by upstream's Python; a user cannot chat without them.

## What Changes

- Write the minimal `splash-chat`: load the tokenizer and chat template from the installed model directory, render text conversations, encode prompts, and decode streamed tokens to text.
- Text only. Tools, structured output, images and reasoning controls are Phase 2a.

## Capabilities

### New Capabilities

- `chat-preparation`: Prepare prompts and decode output in Rust.

### Modified Capabilities

None.

## Impact

- Phase: `phase-1-rust-server`. Depends on: `p1-workspace-scaffold`.
- Rust only. No change under `vendor/splash`. No prompt or completion content in any log.
- Nothing is built or run until the phase boundary (VLBV B4).
