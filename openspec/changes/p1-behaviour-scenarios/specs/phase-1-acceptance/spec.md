## ADDED Requirements

### Requirement: A single user chats without Python

The scenario set SHALL show a streamed chat completion through `rustysplashd` with no Python process running.

#### Scenario: A single user chats without Python

- **WHEN** a user sends a streaming chat completion to a ready `rustysplashd`
- **THEN** more than one content token arrives as server-sent events ending with a done event, and no Python process is in the server's process tree

### Requirement: The engine recovers from a crash

The scenario set SHALL show that a killed engine yields an `engine_recovering` error and that service resumes.

#### Scenario: The engine recovers from a crash

- **WHEN** the engine process is killed while a request is in flight
- **THEN** the client receives an `engine_recovering` error and a new request succeeds once the engine has restarted

### Requirement: A Rust host generates text with no HTTP listener

The scenario set SHALL show managed-mode generation with no listening TCP port.

#### Scenario: A Rust host generates text with no HTTP listener

- **WHEN** a minimal Rust application links `splash-core` in managed mode and requests a streamed chat completion
- **THEN** it receives typed content events ending with a completion event, and no TCP port is listening in the host or the engine process

### Requirement: Dropping a stream cancels generation

The scenario set SHALL show that dropping a stream stops the engine.

#### Scenario: Dropping a stream cancels generation

- **WHEN** a host drops the stream of a long generation
- **THEN** the engine reports no active requests

### Requirement: A managed engine does not outlive its host

The scenario set SHALL show that the engine exits with its host.

#### Scenario: A managed engine does not outlive its host

- **WHEN** a managed host exits without calling shutdown
- **THEN** the engine process exits

### Requirement: Two local applications share one engine

The scenario set SHALL show a second application attaching to a running sidecar.

#### Scenario: Two local applications share one engine

- **WHEN** a second application starts in managed mode while a sidecar is running
- **THEN** it attaches to the sidecar and only one engine process holds model weights

### Requirement: A sidecar is local only

The scenario set SHALL show that a sidecar refuses connections that do not come over loopback.

#### Scenario: A sidecar is local only

- **WHEN** a connection is made to the sidecar's port on the Mac's non-loopback address
- **THEN** the connection is refused

### Requirement: First baseline through the service

The first decode and prefill speeds measured through `rustysplashd` SHALL be recorded in `docs/discovery/baseline.md` as measured values.

#### Scenario: The baseline is recorded

- **WHEN** the boundary run has finished
- **THEN** `docs/discovery/baseline.md` carries the prompt and completion token counts, prefill and decode times and the memory state of that run
