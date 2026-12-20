## ADDED Requirements

### Requirement: Start and readiness

The supervisor SHALL start the engine with the configured model directory and options and report Ready only after the engine's Ready frame.

#### Scenario: The engine becomes ready

- **WHEN** the supervisor is started with a valid model directory
- **THEN** its state changes from Starting to Ready and carries the engine's lane count, context limit and vocabulary size

#### Scenario: A start is refused

- **WHEN** the engine answers with StartFailed of kind Model
- **THEN** the supervisor returns a start error naming that kind and does not relaunch

### Requirement: Request routing

The supervisor SHALL deliver each engine event to the request whose id it names, in order, ending with exactly one terminal event.

#### Scenario: A request streams tokens

- **WHEN** a text request is submitted to a ready engine
- **THEN** its caller receives a Started event, one or more Tokens events and then one Done event

### Requirement: Cancellation

The supervisor SHALL send Cancel for a request whose caller drops its event stream or asks to cancel.

#### Scenario: A dropped stream cancels

- **WHEN** the caller drops the event stream of a running request
- **THEN** a Cancel frame is written and the engine later reports no active requests

### Requirement: Failure detection and recovery

When the engine process dies or stops answering status for 30 seconds, the supervisor SHALL fail every pending request with EngineRecovering and start a new engine under the restart policy read from upstream.

#### Scenario: The engine is killed during a request

- **WHEN** the engine process receives SIGKILL while a request is streaming
- **THEN** that request ends with EngineRecovering, the state becomes Recovering and then Ready, and a request submitted after that completes

#### Scenario: A crash loop stops

- **WHEN** the engine fails six times in a row, each within 60 seconds of starting
- **THEN** the supervisor stops relaunching, its state is Failed and new requests end with EngineFailed

### Requirement: The engine does not outlive its host

The supervisor SHALL arrange that the engine exits when the host process exits for any reason.

#### Scenario: The host is killed

- **WHEN** the host process is killed with SIGKILL while the engine is ready
- **THEN** the engine process exits within 30 seconds

### Requirement: Logging

The supervisor SHALL log ids, sizes, timings and counts only, and SHALL NOT log token ids or text.

#### Scenario: A request is logged

- **WHEN** a request completes
- **THEN** the log lines for it carry its id, token counts and timings and no token id or text
