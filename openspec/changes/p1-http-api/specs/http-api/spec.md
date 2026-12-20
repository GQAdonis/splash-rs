## ADDED Requirements

### Requirement: Streaming chat completion

A streaming chat completion SHALL return server-sent events of content deltas, a final chunk with a finish reason, and a terminating `[DONE]` event.

#### Scenario: A user streams a reply

- **WHEN** a client posts a chat completion with `stream` true to a ready server
- **THEN** it receives at least two content chunks, then a chunk whose `finish_reason` is `stop` or `length`, then `data: [DONE]`

### Requirement: Complete chat completion

A non-streaming chat completion SHALL return one JSON object with the assistant message, a finish reason and token usage.

#### Scenario: A user requests a whole reply

- **WHEN** a client posts a chat completion with `stream` false and `max_tokens` 32
- **THEN** the response has status 200, non-empty `choices[0].message.content` and `usage.completion_tokens` between 2 and 32

### Requirement: Model list

`GET /v1/models` SHALL list the served model with its context limit.

#### Scenario: A client lists models

- **WHEN** a client requests `/v1/models` on a ready server
- **THEN** the response lists exactly one model, whose id is the served model

### Requirement: Health and readiness

`GET /ready` SHALL return 200 only while the engine is ready, and `GET /health` SHALL return 200 while the process runs.

#### Scenario: The engine is recovering

- **WHEN** the engine has been killed and has not yet restarted
- **THEN** `/health` returns 200 and `/ready` returns 503

### Requirement: Errors during recovery

A request that arrives or is in flight while the engine is recovering SHALL receive an `engine_recovering` error.

#### Scenario: A request is in flight when the engine dies

- **WHEN** the engine process is killed during a streaming response
- **THEN** the client's stream ends with an error event whose code is `engine_recovering`, and a new request succeeds once `/ready` returns 200

### Requirement: Unsupported requests are refused

A request using `n` other than 1, `logprobs`, tools, structured output or images SHALL be refused with status 400 naming the field.

#### Scenario: A client asks for two choices

- **WHEN** a client posts a chat completion with `n` 2
- **THEN** the response has status 400 and its error message names `n`

### Requirement: Public API only

`splash-api` SHALL depend on `splash-core` and SHALL NOT depend on `splash-engine`, `splash-protocol` or `splash-chat`.

#### Scenario: A reader inspects the manifest

- **WHEN** a maintainer reads the `splash-api` manifest
- **THEN** its only workspace dependency is `splash-core`
