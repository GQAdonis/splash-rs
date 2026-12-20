## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Write `docs/decisions/0001-toolchain.md` with tool versions, the checkout used and the exact build commands.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Build in `/Volumes/T7/Projects/references/splash` checked out at the pinned commit, not inside `vendor/splash`. Travis asked for builds there, and upstream's Makefile writes `build/` and `.venv/` into its own tree.
- Use upstream's targets as documented in `docs/validate.md`: `make` for the engine, `make install MODEL=...` when a model is needed. No wrapper scripts.
- Upstream's `make install` creates a Python virtual environment for upstream's own server. That is upstream's tooling used for the baseline, not project code.

## Risks / Trade-offs

- The M1 kernels may fail to compile with Metal 32023.922. That reopens the target-Mac decision.
