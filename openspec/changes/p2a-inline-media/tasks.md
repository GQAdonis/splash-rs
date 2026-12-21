## 1. Read inline images and PDF pages safely

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**, bins/rustysplashd/**, bins/rustysplash-document-worker/**

Predecessor: p2a-constrained-generation. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Bind approved decoder features and implement size checks, model-specific image preparation, ordered placeholders and per-span identity (MEDIA-1)
- [ ] 1.2 Use the approved Rust PDF dependency in a disposable worker with confined launch, bounded page text and rasterization, supervision and cleanup (MEDIA-1)
- [ ] 1.3 Encode pixel replies, correlate missing spans with active requests, and release retained media on completion or cancellation (MEDIA-1)

**1.2 · MEDIA-1** — Use Xberg xberg-native-pdf for both page text and whole-page rasterization, including vector shapes, only in the restricted Rust worker. Require the observed confined Xberg worker for both operations. Missing proof blocks PDF support. Any PDFium or in-process fallback is FAIL.

**1.1 · MEDIA-1** — Independently witness rejection before raster decoding when JPEG scan count × source pixels exceeds 3,355,443,200. The 51-scan 8192 × 8192 case is within each individual maximum but exceeds the combined limit. See pinned server/images.py:193–232.

See [Task model assignments](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/plan.md#task-model-assignments) for `phase-2a-chat-completions-parity` / `p2a-inline-media` / 1.1, 1.2, 1.3. Await owner review before implementation.
