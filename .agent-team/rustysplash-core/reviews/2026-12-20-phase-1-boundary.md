# Phase 1 boundary review · 2026-12-20

**Blocked pending owner decision.** The eight adopted scenarios passed. Two reachable cases fall outside the recorded observations. Hold the unsigned drafts while these findings are open.

The lead recorded this independent read-only review of the Phase 1 diff through `137012f` and the [resumed evidence](../../../.kbd-orchestrator/phases/phase-1-rust-server/boundary-results-b5-2-resumed.json). The native reviewer worked in a separate context with no outside review service or execution. The review did not independently verify every dependency call or registry entry.

## High · Request deadline

A live sidecar can accept TCP and then stop responding. [Attach](../../../crates/splash-core/src/attach.rs#L104) sets a connect timeout. Readiness and status can wait indefinitely after connecting. [Chat](../../../crates/splash-core/src/attach.rs#L268) awaits response headers before starting the stream timer. A stalled peer can therefore exceed [the request deadline](../../../crates/splash-core/src/types.rs#L128). [Managed preparation](../../../crates/splash-core/src/managed.rs#L245) also runs before the [engine starts timing](../../../crates/splash-engine/src/engine.rs#L266).

Proposed repair after approval. Bound readiness and status requests. Set one expiration at chat entry, charge preparation and connection time against it, and enforce the remaining time through headers, error bodies, streaming and backpressure. Preserve typed deadline errors and cancellation. Proposed observation for an authorized boundary is a sidecar that accepts a request but withholds its headers beyond the deadline.

## Medium · Discovery and allowed hosts

The [configuration](../../../bins/rustysplashd/src/config.rs#L492) accepts a [loopback subset](../../../crates/splash-api/src/authority.rs#L29) such as only `localhost`. The [daemon](../../../bins/rustysplashd/src/serve.rs#L146) listens on and publishes `127.0.0.1`. Attach uses that IP as the HTTP authority. The [Host check](../../../crates/splash-api/src/authority.rs#L80) then returns 403 even when the sidecar is ready.

Proposed repair after approval. Require the published IP in the daemon's allowed list and explain the configuration error at startup. Keep the default list, loopback binding and Origin rejection unchanged. This would reject some currently accepted configurations. A future authorized observation should distinguish a localhost-only list from one that includes the published IP.

Neither case was executed. The findings do not change the recorded verdicts. No repair or additional run was authorized.
