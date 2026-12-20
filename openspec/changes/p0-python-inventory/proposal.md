## Why

`docs/discovery/python-inventory.md` was written from an older copy and has 4 open questions. It is the list of everything Rust must replace, so gaps become missing work in Phases 1 to 3.

## What Changes

- Redo the inventory from `server/` and `install/` at the pinned commit.
- Locate tokenization, sampling, image preprocessing and weight conversion.
- Note what the M1 fork changed on the Python side.

## Capabilities

### New Capabilities

- `python-inventory`: Redo the Python inventory against the pinned engine.

### Modified Capabilities

None.

## Impact

- Documents under `docs/` only. No product code and no change under `vendor/splash`.
- Phase: `phase-0-discovery`. Depends on: nothing.
