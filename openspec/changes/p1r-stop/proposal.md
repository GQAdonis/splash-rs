## Why

Shutdown or terminal failure races with a queued call. Refuse work before engine termination so the Rust host and its clients can use a single local service reliably.

## What Changes

Refuse queued and future commands before terminating the child. Publish failure before terminal cleanup, bound the wait and retain recovery behavior for recoverable faults.

## Capabilities

### New Capabilities

- `p1r-stop` covers H6 in the Phase 1 review.

## Impact

Scope: crates/splash-engine. No vendor or signed parent spec edits.
