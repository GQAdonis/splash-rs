## ADDED Requirements

### Requirement: Finish usage and failure delivery

The gateway MUST preserve anonymous loopback model discovery. Validate stream_options even without streaming. Null options give 400 and null include_usage means false. Complete responses include usage, metrics and timings. Stream assistant role and empty content, ordered deltas, finish with timings, optional empty-choice usage with metrics and exactly one [DONE]. Preserve cached and reasoning counts and conditional draft metrics. Retain typed error details.

#### Scenario: WIRE-1 Read correct token accounting and distinguish success from a failed stream

- **GIVEN** OpenAI-compatible client using the isolated Phase 2a profile
- **WHEN** a caller queries models without credentials and requests complete or streamed chat including an error after headers
- **THEN** the client can distinguish the response, finish reason, timings, optional usage and a terminal error
- **AND** Check exact order and cardinality, per-response identity, nonnegative timings, count equality and total arithmetic. Verify invalid_request_error on unknown model and server_error for a 5xx cause. Require one classified error, one terminator and subsequent service recovery.

#### Scenario: Error after stream start

- **WHEN** the owned engine fails after the assistant event
- **THEN** the client receives an error event followed by exactly one [DONE] and no success finish

#### Scenario: Model errors and optional fields

- **WHEN** a client selects absent-model-2a, then compares null stream options with null include_usage on the served model
- **THEN** the wrong model gives 404 model_not_found, null options give 400 and null include_usage disables the usage chunk
- **AND** the client retains applicable error details and timing data without recording message text

#### Scenario: WIRE-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Require a credential-free GET returning 200, object list and exactly one model with ID mlx-community/Qwen4-35B-A3B-4bit from the independently identified model directory. Use that returned value directly on subsequent valid requests. Record provenance and confirm no fallback. Exercise unknown model, null options and null include_usage separately.
- **AND** A 401, empty or wrong catalog, hardcoded substitute or unlinked request fails. Require exact message, type and code from the reviewed 404 case, 400 for null options and no usage chunk for null include_usage. Check engine-observed counts against the same requests and preserve finish timings. Never log error text.

#### Scenario: WIRE-1 Report detailed usage on the same observed turns

- **WHEN** a client reads complete responses and streams with usage enabled
- **THEN** In each complete and usage-enabled streamed set run a cold/warm pair sharing a reviewed prefix in one home, an enabled-reasoning turn, a draft-active turn and a draft-inactive turn. Require a positive warm hit, nonempty counted reasoning and both positive and zero draft activity.
- **AND** Correlate independent engine matched, drafted and accepted token counts by request ID. Count reasoning independently from the same committed tokens using the pinned tokenizer and reviewed prompt, opening, closing and tool boundaries.
- **AND** Require usage.prompt_tokens_details.cached_tokens and timings.cache_n to equal the matched prefix count and usage.completion_tokens_details.reasoning_tokens to equal the independent reasoning count. Require timings.draft_n and timings.draft_n_accepted exactly when drafted tokens exceed zero, equal to drafted and accepted counts respectively. Both must be absent when inactive. Missing activation evidence is BLOCKED. Incorrect values or field presence on observed activity are FAIL.

#### Scenario: Typed errors survive transport

- **WHEN** a request encounters real queue saturation or an engine rejection
- **THEN** Keep the OpenAI error message, type and code. Preserve engine_code, retryable and retry_after_seconds when applicable. Compare Attach recovery to Managed using fixtures/wire.json, including 503 frontend_overloaded as EngineBusy. Pass engine messages only to the requester and never log them.

Evidence is required through GET /v1/models then POST /v1/chat/completions with complete responses and streams with and without usage. Covers selected error classes and order, not every SDK or timing magnitude. Missing independent references block this claim.

### Requirement: Bounded admission and recovery

The daemon MUST default to 128 MiB per request and max(512 MiB, twice the configured cap) retained in aggregate. Hold generation slots through response completion. Bound idle uploads at 30 seconds and total upload at 30 seconds plus length divided by 512 KiB/s, clipped by the request deadline. Disallow Origin and nonpermitted Host. Require exactly one positive Content-Length, no Transfer-Encoding, absent or identity content encoding and a single JSON or application/*+json content type.

#### Scenario: LIMIT-1 Keep the service available through large inputs, stalled peers and cancellation

- **GIVEN** Loopback operator using the isolated Phase 2a profile
- **WHEN** clients reach the configured byte edge, hold capacity, stall, disconnect and then release pressure
- **THEN** admitted requests remain bounded, disallowed inputs fail promptly, controls stay reachable and new work can complete
- **AND** Accept exactly the cap and return 413 one byte above it. Distinguish 400 framing, 415 type or encoding, overload 503 frontend_overloaded with Retry-After, and stalled-peer cleanup. Confirm rejected authority cannot reach generation, then fill capacity again and complete a fresh request.

#### Scenario: Invalid request authority

- **WHEN** the request includes Origin or uses a Host outside the configured allowlist
- **THEN** the server returns 403 before generation

#### Scenario: Admission before decoding

- **WHEN** the server holds 32 generation slots and slow peers keep response bodies open under the default configuration
- **THEN** a new generation receives 503 frontend_overloaded with Retry-After while control endpoints retain connection capacity
- **AND** the service enforces 128 JSON containers and releases byte reservations and slots after response completion, timeout or disconnect

#### Scenario: LIMIT-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Run two fixed pressure profiles sequentially. First use the 128 MiB default then a 1 MiB edge override. Second use an approved 320 MiB cap with a 640 MiB aggregate. Synchronize declared-length uploads after reservation before body delivery. From 512 MiB held, the second profile must admit a further 128 MiB. Refuse one more byte at the applicable ceiling with 503 and release all on disconnect. No large prompt reaches inference. In a separate default-profile subcase hold a real decoded structured job before completion and observe its nonzero retained charge R independently from the compact encoding of its retained response schema and other nonempty components under server/connections.py:530–559. Use no images here. With the job alive reserve 512 MiB minus R in legal chunks on other connections, then request one further byte.
- **AND** With a 60 s outer limit, measure 30 s idle from last received byte, then a 1 MiB total deadline of 32 s from upload start with 1 KiB progress each second. With a 5 s outer deadline require clipping at 5 s. Require 408 request_timeout on readable sockets, elapsed within minus 0.25 to plus 1 s and release within 2 s of timeout or disconnect. Require monotonic server and client observations, synchronized reservation counts, a slow-reader slot held through response, control access and full recovery. Unknown synchronization blocks timing claims. Observe 503 while the job retains R, then admit that byte within 2 s after its last consumer releases the input with all filler reservations still held. Synchronize at real retention and release barriers. If those windows cannot be observed the case is BLOCKED. Distinguish retained bytes from generation slots.

#### Scenario: LIMIT-1 Reject invalid HTTP framing

- **WHEN** a loopback client sends each invalid framing case in limits-host.json on a fresh connection
- **THEN** Require HTTP 400 before generation for absent, zero, identical duplicate or conflicting Content-Length and for Transfer-Encoding. Confirm no retained charge or slot remains after each rejection and a new valid request succeeds.

#### Scenario: LIMIT-1 Distinguish a JSON suffix from duplicate content types

- **WHEN** a client sends the same valid body on separate connections with the content-type variants in limits-host.json
- **THEN** Require HTTP 200 and one dispatch for a single application/vnd.orchard+json. Reject duplicate Content-Type with 415 before generation. Require release and healthy follow-up for both.

Evidence is required through Loopback POST /v1/chat/completions with bounded raw clients plus GET /health and GET /v1/models. Controlled local concurrency only. Excludes fleet throughput and hostile-network claims. Missing independent references block this claim.

#### Scenario: SCHEMA-1 Restrict validation budgets to the operator

- **WHEN** the operator sets pattern budgets or a caller attempts to override either budget
- **THEN** Only the operator may lower pattern_match_timeout_us and pattern_cpu_budget_us. Resolve positive integer microseconds from defaults (50000 and 10000000 respectively), YAML, RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US and RUSTYSPLASH_PATTERN_CPU_BUDGET_US, then --pattern-match-timeout-us and --pattern-cpu-budget-us. Reject zero, negative, fractional, overflowing or above-default values at startup with exit 2 before binding. Reject either top-level client field with HTTP 400 unsupported_field before dispatch. Observe both effective values and precedence.
