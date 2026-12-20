## Why

A 65th request reaches a full default engine. Bound outstanding engine work and return engine_busy so the Rust host and its clients can use a single local service reliably.

## What Changes

Refuse additional work before writing it with typed retryable engine_busy. Keep existing streams alive and release capacity at termination. Expose the configurable limit of 64 through all configuration sources.

## Capabilities

### New Capabilities

- `p1r-admission` covers H5 in the Phase 1 review.

## Impact

Scope: crates/splash-engine, crates/splash-core, crates/splash-api, bins/rustysplashd. No vendor or signed parent spec edits.
