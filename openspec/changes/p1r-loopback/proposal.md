## Why

A browser supplies Origin or a request uses a missing, duplicate, malformed or unapproved Host. Reject untrusted HTTP authorities and every Origin so the Rust host and its clients can use a single local service reliably.

## What Changes

Refuse the request before any endpoint side effect. Accept an approved loopback authority without Origin. Configuration in ApiConfig cannot authorize public hosts.

## Capabilities

### New Capabilities

- `p1r-loopback` covers H4 in the Phase 1 review.

## Impact

Scope: crates/splash-api, bins/rustysplashd. No vendor or signed parent spec edits.
