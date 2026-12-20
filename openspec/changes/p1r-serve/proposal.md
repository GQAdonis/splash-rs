## Why

A daemon serves the public chat endpoint and receives shutdown. Keep Axum serving inside splash-api so the Rust host and its clients can use a single local service reliably.

## What Changes

The daemon SHALL pass its listener and shutdown signal to splash-api. Only splash-api depends on Axum. Preserve graceful shutdown and error propagation.

## Capabilities

### New Capabilities

- `p1r-serve` covers H3 in the Phase 1 review.

## Impact

Scope: crates/splash-api, bins/rustysplashd. No vendor or signed parent spec edits.
