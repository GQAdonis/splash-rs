## ADDED Requirements

### Requirement: Protocol record matches the pinned engine

`docs/discovery/engine-protocol.md` SHALL describe transport, framing, message types, lifecycle, errors and restart for the engine at the pinned commit.

#### Scenario: Version is current

- **WHEN** a maintainer compares the document with `runtime/engine/Protocol.hpp` at the pinned commit
- **THEN** the protocol version and status schema version in the document match the source (20 and 8)

### Requirement: Claims carry their evidence

Every claim in the protocol record SHALL be marked read, measured or unverified.

#### Scenario: An item could not be checked

- **WHEN** an open item cannot be settled against the running engine
- **THEN** it stays marked unverified with the reason

### Requirement: D2 finding

The protocol record SHALL state whether D2 (engine as a supervised child process) is confirmed or flipped, with the evidence.

#### Scenario: Engine is a separate process

- **WHEN** the source and a running engine show the server talks to the engine over a transport
- **THEN** D2 is recorded as confirmed
