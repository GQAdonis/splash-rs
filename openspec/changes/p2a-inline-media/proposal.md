# Read inline images and PDF pages safely

## Why

A reader needs the visual facts in a figure as well as the text on the same page. Cached input or text-only extraction can hide a missing image path.

## What Changes

Use cand-003 for the four source codecs with pre-decode bounds. Bind the model processor and grid explicitly. Preserve ordered text and pixels through both public modes. Restrict PDF processing to a disposable Rust worker, a reviewed profile, empty environment, necessary resources and inherited descriptors. Reap on every exit. The engine only receives bytes for requested spans. Prefer Xberg’s xberg-native-pdf 1.5.5 for page text and rasterization without PDFium. This is a Spec-stage recommendation after the owner asked about Xberg and Rust-only processing. It supersedes the Analyze preference for cand-004 for this draft only. Verify dependency closure and fidelity before claiming equivalence. Do not load PDFium, enable OCR or broaden the format set.

## Capabilities

### New Capabilities

- `inline-vision` — Ordered offline media.

### Modified Capabilities

None in the published spec tree. This extends the Phase 1 change set.

## Impact

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**, bins/rustysplashd/**, bins/rustysplash-document-worker/**

Predecessor: p2a-constrained-generation. Changes sharing paths are serialized in numbered order in the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md). No implementation, release, vendor edits or Phase 2b routes are authorized here.
