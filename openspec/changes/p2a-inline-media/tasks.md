## 1. Read inline images and PDF pages safely

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**, bins/rustysplashd/**, bins/rustysplash-document-worker/**

Predecessor: p2a-constrained-generation. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Bind approved decoder features and implement size checks, model-specific image preparation, ordered placeholders and per-span identity (MEDIA-1)
- [ ] 1.2 Use the approved Rust PDF dependency in a disposable worker with confined launch, bounded page text and rasterization, supervision and cleanup (MEDIA-1)
- [ ] 1.3 Encode pixel replies, correlate missing spans with active requests, and release retained media on completion or cancellation (MEDIA-1)
