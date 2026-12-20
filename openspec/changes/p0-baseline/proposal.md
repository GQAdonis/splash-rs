## Why

The project goal is multi-user serving at single-user engine speed. Without numbers from the unmodified engine on this M1 Max there is nothing to compare Phase 1 against, and decision 2 cannot be closed.

## What Changes

- Write the baseline procedure, then run it with upstream's own benchmarks and server.
- Record decode and prefill speed at short, 32K and 128K prompts, cached time to first token, throughput at 1, 2, 4 and 8 concurrent requests, and the memory plan.
- Record whether macOS aborted any GPU command during the runs.

## Capabilities

### New Capabilities

- `performance-baseline`: Record the upstream baseline on the target Mac.

### Modified Capabilities

None.

## Impact

- Documents under `docs/` only. No product code and no change under `vendor/splash`.
- Phase: `phase-0-discovery`. Depends on: `p0-engine-build`, `p0-model-files`.
