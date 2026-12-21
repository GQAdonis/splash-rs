# Phase 2a · Engine boundary findings

For a host to consume structured answers and visual facts, the gateway must answer engine requests during generation. Local source only, against Splash 4e1b206c. Upstream paths below are relative to `vendor/splash`.

## What requires Rust work

`crates/splash-protocol/src/event_decode.rs:64–71` decodes both requests, but `client.rs:13–42,96–98` lacks MaskResponse and ImagePixels. `crates/splash-engine/src/serving.rs:267–272` treats both events as failures. A grammar or image library alone cannot supply the missing replies. The existing private pipes support both operations without native engine changes.

## B and C · Isolate speculative branches

One mask may be outstanding per request. Match both IDs and return exactly (simulated tokens + 1) × wordsPerMask words within five seconds. The initial anchor has one row. Every row must allow a token. The first verification row must admit the pending anchor, least significant bit first. Forced pairs carry ascending row indices and vocabulary tokens (`runtime/engine/NativeRuntime.cpp:277–294,488–506`, `runtime/model/Runtime.cpp:4803–4827`, `runtime/Supervision.hpp:52–54`).

Only committed tokens advance the persistent matcher. Pin-compatible behavior requires independent forward branch copies. Splash documents a rollback cache error in LLGuidance 1.8.0. Rejected branches inherit the parent mask and force nothing. Cap forced runs per row at Ready.maskRows − 1. A longer named-tool prefix previously closed the connection (`server/constraints.py:51–129`). Require a branching observation and a long forced prefix. Fifty valid outputs alone cannot establish either path.

## F · Observe fresh pixels

Request metadata carries sorted spans. Start or resume pulls only missing spans, one RGB frame per requested index (`runtime/engine/Protocol.hpp:147–152,178–180,293–301,379–388`). A warm prefix could hide a missing pixel path. Require a fresh visual marker and nonzero matching request and reply counts. Ready advertises vision without the model's patch side (`runtime/engine/Bootstrap.mm:119–139`). Bind the processor and geometry explicitly. Rust assumes 16 pixels (`crates/splash-protocol/src/limits.rs:38–42`). Verify orientation, compositing, bicubic resizing and digest inputs against `server/images.py:256–294`.

## Assumptions and unknowns

Assume the selected weights support vision. Matcher copy semantics, tokenizer alignment, actual mask latency and pixel fidelity remain unverified. Preserve bounded provider work, cancellation and engine generation isolation (`server/runtime.py:1748–1843`). Record only IDs, counts, timings and match outcomes. No execution occurred.
