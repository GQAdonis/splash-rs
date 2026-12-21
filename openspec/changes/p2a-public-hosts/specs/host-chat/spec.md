## ADDED Requirements

### Requirement: Equivalent public chat results

The library MUST expose the shared tool, structured output, reasoning and media behavior through its public request and event surface. Preserve text compatibility, server-derived cache salt, priority ceiling and a common deadline across preparation and delivery. Bound slow consumers and cancellation. Treat frontend_overloaded as EngineBusy in either mode. Do not stop the daemon when Attach drops.

#### Scenario: HOST-1 Change between Managed and Attach while preserving tool identity, accounting and ownership

- **GIVEN** Embedding host using the isolated Phase 2a profile
- **WHEN** each host requests a named place call and submits the local tool result using its returned ID
- **THEN** both hosts receive the right typed arguments, final visible fact, reasoning separation, timings, usage and a typed busy refusal
- **AND** Compare typed values, call linkage within each run, final fact, finish, timing presence and usage arithmetic. Require EngineBusy on real saturation, no second engine and continued owner service after detach. No equality of generated IDs or timings between modes.

#### Scenario: Busy engine

- **WHEN** an otherwise valid host request meets the full pending queue
- **THEN** both host modes report EngineBusy and the attached client leaves the owner alive

#### Scenario: Attachment ownership

- **WHEN** a consumer stalls and drops an attached stream during real work
- **THEN** cancellation releases the request within the configured deadline without starting another engine
- **AND** a subsequent request on the independently owned daemon succeeds

#### Scenario: HOST-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** In each real mode exercise the named tool round trip plus one strict-schema object, an enabled reasoning stream and the cold image and two-page PDF fixture. Compare structured types, channel offsets, figures and page facts using C, D and F references. Independently record actual engine counters per turn and compare host usage. Use distinct fresh server homes for Managed and the daemon. In each mode time one real streamed request from public invocation with a five-second budget. Use controlled resource contention during actual setup for 1–2 seconds, then withhold further delivery past the original deadline while keeping the consumer connected. Use independent monotonic setup and delivery observations and no replacement backend.
- **AND** For each mode require one nonzero server install-salt interpreted as 16 little-endian bytes and Normal priority on actual frames. Compare in memory to the independently provisioned home. Preserve the Phase 1 refusal of non-null client cache_salt and priority at the HTTP edge, including foreground escalation. Require 400 unsupported_field and no frame for each. No client override through public host requests. Require exact positive per-turn input and output counts and total from Done, typed EngineBusy on saturation, and no dropped rich fields on either mode. Require expiry at 5 s from the original start within 0.25 s, no success, no later delivery and confirmed cancellation and release within 2 s. The measured preparation interval must be 1–2 s. A missing setup or delivery stall blocks the timing claim.

#### Scenario: Typed errors survive transport

- **WHEN** a request encounters real queue saturation or an engine rejection
- **THEN** Keep the OpenAI error message, type and code. Preserve engine_code, retryable and retry_after_seconds when applicable. Compare Attach recovery to Managed using fixtures/wire.json, including 503 frontend_overloaded as EngineBusy. Pass engine messages only to the requester and never log them.

Evidence is required through Public Splash chat_stream and chat through Managed, then Attach to a separately owned loopback daemon. Selected chat journeys only. No proof for every downstream host or lifecycle event. Missing independent references block this claim.
