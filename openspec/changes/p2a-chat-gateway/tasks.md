## 1. Serve complete and streamed Chat Completions within input limits

scope: crates/splash-api/**, bins/rustysplashd/**, bins/rustysplash/**, crates/splash-core/**, docs/**

Predecessor: p2a-public-hosts. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Enforce loopback authority, framing, shared retained bytes, connection and request admission plus upload deadlines and cancellation (WIRE-1, LIMIT-1)
- [ ] 1.2 Map public chat fields and validation, anonymous discovery, complete responses, streamed deltas, errors and usage to the pinned dialect (WIRE-1, LIMIT-1)
- [ ] 1.3 Expose the new limits through defaults, YAML, environment, flags and effective configuration, and document local operation, restrictions and recovery (WIRE-1, LIMIT-1)
