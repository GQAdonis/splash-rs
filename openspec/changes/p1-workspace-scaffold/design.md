## Context

Toolchain: cargo and rustc 1.100.1, edition 2024. Layout: plan Section 5.3. Pins: `docs/decisions/0002-phase-1-dependencies.md`, in force only once in `versions.toml`.

## Goals / Non-Goals

**Goals:** Scaffold the Cargo workspace.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Virtual workspace, resolver 3, `edition = "2024"` and `rust-version = "1.100.1"` in `[workspace.package]` (the newest stable release on 2026-12-20, set on the owner's instruction; the cucumber fork needs at least 1.88).
- Crates for later phases (`splash-models`, `splash-sched`, `splash-auth`, `splash-net`) are not created. An empty crate is a follow-on idea, not Phase 1 work.
- The scenario crate is `features/` with package name `splash-features`, `publish = false`.
- Workspace lints: `unsafe_code = "forbid"` everywhere except where a crate states a reason; `clippy::all` at warn, so the boundary's `-D warnings` judges it.
- Binary names `rustysplashd` and `rustysplash`: upstream's engine binary is `splash`, and the two would collide. This is an agent choice the owner can overturn before code is written.

## Risks / Trade-offs

- `versions.toml` cannot be edited by an agent. If the pins are not pasted, the workspace declares versions that the authority file does not carry.
