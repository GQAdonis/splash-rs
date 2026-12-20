## Why

Phase 2a claims Chat Completions parity with upstream. Parity needs recorded upstream behavior to compare against.

## What Changes

- Define the Section 9 scenario set with synthetic prompts.
- Capture raw requests, raw responses and rendered prompts from upstream's server.
- Store them in a dated folder with a README naming the engine commit and model revisions.

## Capabilities

### New Capabilities

- `reference-transcripts`: Capture reference transcripts from the upstream server.

### Modified Capabilities

None.

## Impact

- Documents under `docs/` only. No product code and no change under `vendor/splash`.
- Phase: `phase-0-discovery`. Depends on: `p0-engine-build`, `p0-model-files`.
