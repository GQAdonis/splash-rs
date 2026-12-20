## Why

Nothing in Phase 0 that needs a running engine can start until the pinned M1 engine builds on this Mac, and the project has no record of the toolchain that built it.

## What Changes

- Write `docs/decisions/0001-toolchain.md` with tool versions, the checkout used and the exact build commands.
- Build the engine at the pinned commit with its own Makefile, in the references checkout, so `vendor/splash` stays unchanged.
- Record whether the build needs Python and what it produces.

## Capabilities

### New Capabilities

- `engine-toolchain`: Build the pinned M1 engine and record the toolchain.

### Modified Capabilities

None.

## Impact

- Documents under `docs/` only. No product code and no change under `vendor/splash`.
- Phase: `phase-0-discovery`. Depends on: nothing.
