## 1. Serve complete and streamed Chat Completions within input limits

scope: crates/splash-api/**, bins/rustysplashd/**, bins/rustysplash/**, crates/splash-core/**, docs/**

Predecessor: p2a-public-hosts. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Enforce loopback authority, framing, shared retained bytes, connection and request admission plus upload deadlines and cancellation (WIRE-1, LIMIT-1)
- [ ] 1.2 Map public chat fields and validation, anonymous discovery, complete responses, streamed deltas, errors and usage to the pinned dialect (WIRE-1, LIMIT-1)
- [ ] 1.3 Expose the new limits through defaults, YAML, environment, flags and effective configuration, and document local operation, restrictions and recovery (WIRE-1, LIMIT-1)

**1.2 · WIRE-1** — In each complete and usage-enabled streamed set run a cold/warm pair sharing a reviewed prefix in one home, an enabled-reasoning turn, a draft-active turn and a draft-inactive turn. Require a positive warm hit, nonempty counted reasoning and both positive and zero draft activity. Require usage.prompt_tokens_details.cached_tokens and timings.cache_n to equal the matched prefix count and usage.completion_tokens_details.reasoning_tokens to equal the independent reasoning count. Require timings.draft_n and timings.draft_n_accepted exactly when drafted tokens exceed zero, equal to drafted and accepted counts respectively. Both must be absent when inactive. Missing activation evidence is BLOCKED. Incorrect values or field presence on observed activity are FAIL.
