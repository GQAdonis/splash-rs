## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Redo the inventory from `server/` and `install/` at the pinned commit.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Reading only. Compare trees with `git diff --stat dc47951 4e1b206 -- server install` in the references checkout.

## Risks / Trade-offs

- The inventory is large; a missed module surfaces late.
