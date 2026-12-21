## 1. Serve complete and streamed Chat Completions within input limits

scope: crates/splash-api/**, bins/rustysplashd/**, bins/rustysplash/**, crates/splash-core/**, docs/**

Predecessor: p2a-public-hosts. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Enforce loopback authority, framing, shared retained bytes, connection and request admission plus upload deadlines and cancellation (WIRE-1, LIMIT-1)
- [ ] 1.2 Map public chat fields and validation, anonymous discovery, complete responses, streamed deltas, errors and usage to the pinned dialect (WIRE-1, LIMIT-1)
- [ ] 1.3 Expose the new limits through defaults, YAML, environment, flags and effective configuration, and document local operation, restrictions and recovery (WIRE-1, LIMIT-1)

**1.2 · WIRE-1** — In each complete and usage-enabled streamed set run a cold/warm pair sharing a reviewed prefix in one home, an enabled-reasoning turn, a draft-active turn and a draft-inactive turn. Require a positive warm hit, nonempty counted reasoning and both positive and zero draft activity. Require usage.prompt_tokens_details.cached_tokens and timings.cache_n to equal the matched prefix count and usage.completion_tokens_details.reasoning_tokens to equal the independent reasoning count. Require timings.draft_n and timings.draft_n_accepted exactly when drafted tokens exceed zero, equal to drafted and accepted counts respectively. Both must be absent when inactive. Missing activation evidence is BLOCKED. Incorrect values or field presence on observed activity are FAIL.

**1.3 · SCHEMA-1 settings** — Only the operator may lower pattern_match_timeout_us and pattern_cpu_budget_us. Resolve positive integer microseconds from defaults (50000 and 10000000 respectively), YAML, RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US and RUSTYSPLASH_PATTERN_CPU_BUDGET_US, then --pattern-match-timeout-us and --pattern-cpu-budget-us. Reject zero, negative, fractional, overflowing or above-default values at startup with exit 2 before binding. Reject either top-level client field with HTTP 400 unsupported_field before dispatch. Observe both effective values and precedence. The SCHEMA-1 boundary command owns these observations.

See [Task model assignments](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/plan.md#task-model-assignments) for `phase-2a-chat-completions-parity` / `p2a-chat-gateway` / 1.1, 1.2, 1.3. Await owner review before implementation.
