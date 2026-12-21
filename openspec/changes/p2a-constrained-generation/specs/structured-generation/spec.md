## ADDED Requirements

### Requirement: Isolated constrained answers

The gateway MUST enforce the supported strict response subset, reject unsupported strict response keywords and external references before retrieval, and cap schema depth at 64. Best effort checks the enforceable subset. Strict tools may omit unenforced constraints without postvalidation. Refuse constrained ignore_eos. Keep the 50-answer denominator separate from forced calls and cutoff cases. Do not compare generated text under concurrency.

#### Scenario: SCHEMA-1 Consume validated structured answers under four concurrent requests

- **GIVEN** Application consuming structured data using the isolated Phase 2a profile
- **WHEN** 50 distinct schema requests run four at a time while enough work remains
- **THEN** all 50 reach natural termination with independently validated values and no duplicated or lost request
- **AND** Exactly 50 unique IDs and 50 valid objects at observed width four. Each requires native Stop 0 and wire stop with no matched sequence, client Stop or Cancel, truncation or call. Require divergent sibling masks to match the allowlists and forced runs to fit. A real matched-stop control must be excluded even when wire stop looks natural.

#### Scenario: Client stop during a structured response

- **WHEN** the required district key matches a requested stop inside an unfinished object and the wire reports stop
- **THEN** the answer is excluded from natural completions and cannot replace a scheduled request

#### Scenario: Branch isolation and forced tokens

- **WHEN** a speculative request contains divergent siblings and a forced prefix longer than Ready.maskRows minus one
- **THEN** the initial and simulated masks match the independently specified rows within five seconds and only committed tokens advance persistent state
- **AND** no forced row exceeds Ready.maskRows minus one and a stopped branch inherits its parent mask without forcing a token

#### Scenario: SCHEMA-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Observe all 50 user request IDs from ingress through the matching engine token stream to the actual wire response. In memory independently decode the committed visible bytes per request using the pinned token table, removing only the reviewed boundaries. Outside the 50 schedule one case per listed policy and two divergent branches plus one overlong forced prefix. Bind a preselected child with an independently known allowed set different from its parent. Require both expected and observed inequality before the challenge.
- **AND** Match every wire object to its own engine result by ID and exact in-memory visible bytes. Never compare generated answers between requests. Reject extra keys and non-boolean active in the independent checker. Require 400 before dispatch for depth 65, external references, unsupported strict response keywords and constrained ignore_eos. Require no fetch. For the reviewed unsupported keyword admit and enforce the supported subset in best effort and strict tool cases without claiming the omitted condition. Verify length and matched stop separately as ineligible. Require initial and sibling masks, inherited rejected branches, forced row cap and response within five seconds. Compare actual child and parent row identities in memory against separate fixed expectations. A no-op mutation cannot establish sensitivity.

#### Scenario: SCHEMA-1 Enforce both pattern limits during output validation

- **WHEN** a client requests structured answers using reviewed bounded patterns
- **THEN** Outside the 50 natural completions use three finite, independently reviewed production cases with a capped worker and a separate host watchdog. First succeed below both limits. Then reach the 50 ms timeout on one match. Finally exceed 10 s of matching thread CPU in one validation with every match below 50 ms.
- **AND** Use independent monotonic match intervals and per-thread CPU deltas summed only over matches within that validation. Freeze safe triggers, caps and tolerances before adoption.
- **AND** Require termination at the individual timeout and at the first cumulative crossing respectively. For each affected completed response require HTTP 500 output_validation_failed, no success, released capacity and a healthy next request. A real accepted overrun is FAIL. Unsafe or missing fixtures, pre-evaluation refusal, a limit never reached, missing independent measurements or a watchdog kill leave enforcement BLOCKED.

#### Scenario: SCHEMA-1 Exclude client stops independently of output validity

- **WHEN** a client requests a stop on the district key during a real structured answer outside the 50 and the observer records the matching range before the closing brace
- **THEN** Exclude the real interrupted object even on wire stop. Separately retain a valid cohort object and flip only its match flag in the negative comparison. Reject it as non-natural. The mutation establishes no live post-object match.

Evidence is required through POST /v1/chat/completions with strict response_format, no tools and no stop sequence, 50 distinct requests. Only the specified schema and policy cases. No broad JSON Schema or throughput claim. Missing independent references block this claim.
