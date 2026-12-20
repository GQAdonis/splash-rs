## Why

Two launches share a home, a stale PID is reused, or the port is occupied. Reserve engine ownership before binding or loading so the Rust host and its clients can use a single local service reliably.

## What Changes

Acquire the stable exclusive engine.lock before bind and spawn. Hold ownership through teardown. Advertise only the current owner. Attach only to a live published sidecar or refuse without a second launch. A free lock permits restart. Retain explicit or adjacent lookup and boolean exclusivity.

## Capabilities

### New Capabilities

- `p1r-ownership` covers H1 H2 H7 M13 L4 in the Phase 1 review.

## Impact

Scope: crates/splash-core, crates/splash-engine, bins/rustysplashd. No vendor or signed parent spec edits.
