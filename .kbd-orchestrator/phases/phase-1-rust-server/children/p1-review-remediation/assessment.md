# One Rust service on a 64 GB Mac

Two processes starting together must never load two 31 GB copies. A second app may attach to a live sidecar. A stale PID must never prevent a clean restart. A busy port must fail before spawning. A client needs a retryable refusal when full and a finite outcome on shutdown.

At a9f24a6 builder.rs checks discovery before managed.rs starts the engine and writes discovery afterwards. serve.rs binds first and polls startup even on address conflict. PID reuse can leave an unrelated process looking like an owner. The review at .agent-team/rustysplash-core/reviews/2026-12-20-phase-1-pre-boundary-review.md supplies the remaining leads. Confirm each against pinned source during its task. The existing 28/29 parent tasks include no evidence of a working service.

## Owner decisions on 2026-12-20

- M3 returns request-specific engine text to that caller only. No text in logs, Debug, status or lifecycle errors.
- M7 defaults to 32 MiB with YAML, environment and flag overrides. H4 rejects every Origin and restricts authority to approved loopback hosts.
- L4 uses explicit or adjacent lookup with boolean exclusivity and one engine per home. No memory override.
- The owner excluded unmeasured optimizations. Keep the parent B4 approval and signed amendment gates. Use local roles only, with one independent source review after all production work.

## Prior context and limits

“VLBV: no build or run before B4.” The old discovery deviation expired with Phase 0. “8 changes, 29 tasks” describes the parent only. Binding 2 supersedes the recalled adoption. No knowledge gaps were recorded. The same Git commit in both engine checkouts does not establish the identity of the binary or Metal library. A negative test can exit 101 for an unrelated reason. Correcting these weaknesses requires a signed amendment. There is no child build, fresh budget or separate model run.
