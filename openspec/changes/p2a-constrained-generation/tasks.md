## 1. Constrain generation against the engine vocabulary

scope: Cargo.toml, Cargo.lock, crates/splash-chat/**, crates/splash-protocol/**, crates/splash-engine/**

Predecessor: p2a-chat-semantics. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Use approved grammar and validation pins with offline resolution, schema depth and pattern budgets, and separate strict and best-effort policies (SCHEMA-1)
- [ ] 1.2 Extend the private frame codec and engine dispatch for correlated mask replies, forced-token size limits and stale work cancellation (SCHEMA-1)
- [ ] 1.3 Integrate committed and speculative matchers with chat formatting, bounded workers and truthful termination reporting (SCHEMA-1)
