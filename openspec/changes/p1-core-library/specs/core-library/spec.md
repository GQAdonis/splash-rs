## ADDED Requirements

### Requirement: Managed generation without a listener

A host using Managed mode SHALL receive streamed text as typed events while neither the host nor the engine listens on any TCP port.

#### Scenario: A host streams a reply

- **WHEN** a minimal host builds `Splash` in Managed mode and requests a streamed chat completion
- **THEN** it receives one or more Content events followed by one Done event carrying token counts, and no TCP socket is listening in the host or the engine process

### Requirement: Dropping a stream cancels

Dropping a `ChatStream` before it ends SHALL stop generation in the engine.

#### Scenario: A host drops a long generation

- **WHEN** a host drops the stream after the first Content event of a long generation
- **THEN** the status reports no active requests within 30 seconds

### Requirement: Lifecycle

Dropping `Splash` without calling shutdown SHALL stop a managed engine, and the engine SHALL NOT outlive the host process.

#### Scenario: The host exits without shutdown

- **WHEN** a managed host process exits without calling shutdown
- **THEN** the engine process exits

### Requirement: One engine per Mac

A host in Managed mode SHALL attach to a running `rustysplashd` named by the discovery record instead of starting a second engine.

#### Scenario: A second application starts

- **WHEN** a host starts in Managed mode while a sidecar is running
- **THEN** it generates through the sidecar and only one engine process exists

### Requirement: Server-derived cache salt

Every engine request SHALL carry the install's cache salt, and it SHALL NOT be zero.

#### Scenario: A request is sent

- **WHEN** any chat request reaches the engine
- **THEN** its cache salt field equals the install salt

### Requirement: Stable public surface

The public API SHALL expose no HTTP, server-sent-event or engine protocol type.

#### Scenario: A reader inspects the public API

- **WHEN** a maintainer lists the public items of `splash-core` with the `attach` feature off
- **THEN** none comes from `splash-protocol`, `splash-engine`, `axum`, `hyper` or `reqwest`
