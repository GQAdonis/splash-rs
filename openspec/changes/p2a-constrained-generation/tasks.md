## 1. Constrain generation against the engine vocabulary

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**

Predecessor: p2a-chat-semantics. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Use approved grammar and validation pins with offline resolution, schema depth and pattern budgets, and separate strict and best-effort policies (SCHEMA-1)
- [ ] 1.2 Extend the private frame codec and engine dispatch for correlated mask replies, forced-token size limits and stale work cancellation (SCHEMA-1)
- [ ] 1.3 Integrate committed and speculative matchers with chat formatting, bounded workers and truthful termination reporting (SCHEMA-1)

**1.1 · SCHEMA-1** — Outside the 50 natural completions run A, B, D, C, D once in that order using real completed nonstreaming answers and the same production matcher with operator-only settings. A succeeds at default ceilings of 50 ms elapsed per search and 10 s matching-thread CPU per validation. B reaches a tightened individual deadline with CPU remaining. C exceeds a tightened cumulative budget with every search under the individual limit. D repeats A under the preceding tight settings on the same service. Require effective defaults and tightening only. Reject invalid configuration with exit 2 and client overrides with HTTP 400 unsupported_field before dispatch. Require actual matching and HTTP 200 on A and both D requests. Interrupt the in-flight B search at its deadline and stop C at the first cumulative crossing. Require HTTP 500 output_validation_failed for each, no successful value or further search, worker cleanup and capacity release within two seconds, then healthy D. A witnessed wrong verdict, late check after return or failed cleanup is FAIL. Missing activation, uncertain measurement, unavailable safe fixtures or watchdog intervention alone are BLOCKED. No default exhaustion claim.
