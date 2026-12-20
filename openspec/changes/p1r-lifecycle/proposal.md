## Why

An attached client encounters an error, a host shuts down during recovery or an operator layers configuration. Preserve request errors, cancellation and resolved configuration so the Rust host and its clients can use a single local service reliably.

## What Changes

Preserve typed errors, counts and retry hints. Only the caller may see engine text. Correlate safe logs by request ID. Own tasks and reap children. Bound shutdown and honor repeat signals. Centralize refused fields. Make extensible API types non-exhaustive. Print safe effective settings with defaults below YAML, environment and flags. Default body limit is 32 MiB.

## Capabilities

### New Capabilities

- `p1r-lifecycle` covers M1 M2 M3 M4 M5 M6 M7 M8 M10 M12 in the Phase 1 review.

## Impact

Scope: crates, bins, features. No vendor or signed parent spec edits.
