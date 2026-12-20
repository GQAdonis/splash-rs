## Why

The workspace builds at the approved boundary. Confirm pinned call sites and enforce shared template safety so the Rust host and its clients can use a single local service reliably.

## What Changes

Require ChatTemplate to be Send and Sync at compile time. Read pinned futures, clap, streaming disconnect and lint behavior. Record all unresolved calls. Do not claim runtime disconnect or lint results by inspection.

## Capabilities

### New Capabilities

- `p1r-compatibility` covers F in the Phase 1 review.

## Impact

Scope: crates, bins, features, Cargo.toml. No vendor or signed parent spec edits.
