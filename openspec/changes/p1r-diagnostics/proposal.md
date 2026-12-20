## Why

A client observes a future state or recovery, or an operator supplies invalid logging settings. Align status, subscription and CLI diagnostics so the Rust host and its clients can use a single local service reliably.

## What Changes

Preserve unknown state compatibility. Avoid stale retry advice and duplicate watch notifications. Keep nested engine JSON out of Debug. Resolve settings once, reject invalid logging, distinguish CLI failures and handle hangup. Remove confirmed unused workspace declarations.

## Capabilities

### New Capabilities

- `p1r-diagnostics` covers L1 L3 L5 L6 L8 L13 L14 in the Phase 1 review.

## Impact

Scope: Cargo.toml, crates, bins. No vendor or signed parent spec edits.
