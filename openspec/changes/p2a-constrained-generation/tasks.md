## 1. Constrain generation against the engine vocabulary

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**

Predecessor: p2a-chat-semantics. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Use approved grammar and validation pins with offline resolution, schema depth and pattern budgets, and separate strict and best-effort policies (SCHEMA-1)
- [ ] 1.2 Extend the private frame codec and engine dispatch for correlated mask replies, forced-token size limits and stale work cancellation (SCHEMA-1)
- [ ] 1.3 Integrate committed and speculative matchers with chat formatting, bounded workers and truthful termination reporting (SCHEMA-1)

**1.1 · SCHEMA-1** — Outside the 50 natural completions use three finite, independently reviewed production cases with a capped worker and a separate host watchdog. First succeed below both limits. Then reach the 50 ms timeout on one match. Finally exceed 10 s of matching thread CPU in one validation with every match below 50 ms. Require termination at the individual timeout and at the first cumulative crossing respectively. For each affected completed response require HTTP 500 output_validation_failed, no success, released capacity and a healthy next request. A real accepted overrun is FAIL. Unsafe or missing fixtures, pre-evaluation refusal, a limit never reached, missing independent measurements or a watchdog kill leave enforcement BLOCKED.
