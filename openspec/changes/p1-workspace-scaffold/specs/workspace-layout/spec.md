## ADDED Requirements

### Requirement: Workspace members

The root `Cargo.toml` SHALL be a virtual workspace with exactly the eight Phase 1 members.

#### Scenario: The workspace lists its members

- **WHEN** the boundary packet runs `cargo metadata --no-deps`
- **THEN** it lists `splash-protocol`, `splash-engine`, `splash-chat`, `splash-core`, `splash-api`, `rustysplashd`, `rustysplash` and `splash-features`, and no other package

### Requirement: Crate dependency rule

`splash-protocol` and `splash-engine` SHALL NOT depend on any HTTP crate, and `splash-api` SHALL be the only library crate that depends on Axum.

#### Scenario: The engine crates carry no HTTP dependency

- **WHEN** a reader inspects the dependency tree of `splash-engine` and of `splash-core` with default features
- **THEN** neither contains `axum`, `hyper` or `tower`

### Requirement: One place for versions

Every third-party dependency version SHALL be declared once in `[workspace.dependencies]` and SHALL equal the pin in `versions.toml`.

#### Scenario: A crate uses the workspace version

- **WHEN** a member crate declares a third-party dependency
- **THEN** it does so with `workspace = true` and names no version of its own
