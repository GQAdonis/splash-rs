## ADDED Requirements

### Requirement: Serving

`rustysplashd` SHALL serve the HTTP API for the configured model with no Python process running.

#### Scenario: The server starts

- **WHEN** a user starts `rustysplashd` with a model directory and an engine binary
- **THEN** `/ready` returns 200 after the engine loads, and no process named python is a descendant of the server

### Requirement: Loopback only

In Phase 1 the server SHALL listen only on the loopback interface and SHALL refuse any other bind setting.

#### Scenario: Another device connects

- **WHEN** a connection is attempted to the server's port on the Mac's non-loopback address
- **THEN** the connection is refused

#### Scenario: A wider bind is asked for

- **WHEN** the server is started with `bind = "all"`
- **THEN** it exits with a non-zero status and a message naming the setting

### Requirement: Sidecar mode

In sidecar mode the server SHALL publish its address in the discovery record and SHALL exit when its parent process goes away.

#### Scenario: The parent exits

- **WHEN** the parent of a sidecar exits
- **THEN** the sidecar and its engine exit and the discovery record is removed or stale

### Requirement: One server per Mac

The server SHALL refuse to start while the discovery record names a live engine owner.

#### Scenario: A second server starts

- **WHEN** a user starts a second `rustysplashd` while one is running
- **THEN** it exits with a non-zero status naming the running process id

### Requirement: CLI

`rustysplash serve` SHALL run the same server in the foreground and `rustysplash status` SHALL print the running server's status.

#### Scenario: A user checks status

- **WHEN** a user runs `rustysplash status` while a server is ready
- **THEN** it prints the engine state and the served model and exits 0
