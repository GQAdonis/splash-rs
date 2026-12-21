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
- **THEN** Outside the 50 natural completions run A, B, D, C, D once in that order using real completed nonstreaming answers and the same production matcher with operator-only settings. A succeeds at default ceilings of 50 ms elapsed per search and 10 s matching-thread CPU per validation. B reaches a tightened individual deadline with CPU remaining. C exceeds a tightened cumulative budget with every search under the individual limit. D repeats A under the preceding tight settings on the same service.
- **AND** Use independent monotonic search intervals and matching-thread CPU deltas within one validation. Exclude observer cost and nonmatching work. Require a live search at the B deadline and a previous sum at or below and current sum strictly above the C budget. Require at least two positive CPU contributions through the crossing, each search CPU upper bound below the entire C budget, and an independently expected next search that must never begin. Bind profiles, clock uncertainty and caps in pattern-profiles.json before adoption. For C use the six distinct 4096-letter strings in pattern-profiles.json. Measure each search independently on the matching thread. Account for clock resolution and observer error in both bounds. Never use scratch adjustments as live evidence. Trace the actual C thread CPU source, charges, sums and threshold decision independently of the validator.
- **AND** Require effective defaults and tightening only. Reject invalid configuration with exit 2 and client overrides with HTTP 400 unsupported_field before dispatch. Require actual matching and HTTP 200 on A and both D requests. Interrupt the in-flight B search at its deadline and stop C at the first cumulative crossing. For C require a 3 µs CPU budget, the first CPU upper at most 2750 ns and the first two CPU lowers summing to at least 3250 ns, each CPU interval strictly inside (0, 3000) ns. Both elapsed upper bounds must be below 50 ms. Verify the exact completed array and ordered searches on its first two items in memory. No third search may start. Require HTTP 500 output_validation_failed for each, no successful value or further search, worker cleanup and capacity release within two seconds, then healthy D. Check C immediately after each completed search before any next dispatch or successful delivery. A witnessed wrong verdict, a B deadline checked only after return, a missed C crossing or failed cleanup is FAIL. Independently trace the clock reads feeding the production accumulator on the matching thread and the actual charges and decision, bound to request and validation IDs. Require thread CPU as the source, a zero initial total, each charge inside its matching-only interval and each running total equal to the exact sum of charges inside the summed bounds. A reported clock label alone is insufficient. Link the second update above 3000 ns to the error. Missing independent evidence is BLOCKED. A witnessed wrong source, charge, sum or decision is FAIL. Missing activation, uncertain measurement, unavailable safe fixtures or watchdog intervention alone are BLOCKED. No default exhaustion claim.

#### Scenario: SCHEMA-1 Exclude client stops independently of output validity

- **WHEN** a client requests a stop on the district key during a real structured answer outside the 50 and the observer records the matching range before the closing brace
- **THEN** Exclude the real interrupted object even on wire stop. Separately retain a valid cohort object and flip only its match flag in the negative comparison. Reject it as non-natural. The mutation establishes no live post-object match.

Evidence is required through POST /v1/chat/completions with strict response_format, no tools and no stop sequence, 50 distinct requests. Only the specified schema and policy cases. No broad JSON Schema or throughput claim. Missing independent references block this claim.
