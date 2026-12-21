# Phase 2a contract for Travis James

**Draft for review.** A person using UAR asks about Vale Orchard. The local place tool must return Juniper Ward and the ID used by the weather tool. The user must see Juniper Ward, 17 °C and usage that agrees with each engine turn. A plausible answer without both tool receipts fails. A second job tests that the first job’s result cannot leak into the next.

Read the [eight scenarios and six changes](specification.md) alongside the [contract matrix and ordered commands](adopted-contract.json). The contract filename is fixed by KBD. This copy has no adoption binding. Its normalized SHA-256 is `633ad8e0514e3f177ac45b018b1e2e099f173931a72d421193853b8d9058ac73`. Finalizing inputs will change that digest.

## Approved in KBD decision 628

| Case | What the revised contract requires | What would invalidate the claim |
| --- | --- | --- |
| SCHEMA-1 | In addition to 50 natural completions at width four, run a successful baseline, a 50 ms single-match timeout and a 10 s cumulative matching CPU challenge. Require the correct errors, release and recovery. | A watchdog kill or an unreached limit cannot demonstrate enforcement. Accepting an overrun fails. |
| WIRE-1 | Observe a warm prefix hit, reasoning and both active and inactive drafting in complete and usage-enabled streamed responses. Compare each detail to evidence from that request. | Correct totals can conceal zeroed details or missing draft counters. |
| TOOL-1 | Read through C3 and resume with A9 in the live UTF-8 bytes of Café Orchard alongside Vale Orchard. Check the reconstructed argument and call index. | An escape sequence or fabricated split leaves live coverage unproven. |
| MEDIA-1 | Use [Xberg](research/xberg.md) in a restricted Rust worker to extract text and render full pages including vector figures. Check confinement, pixels, page order and cleanup independently. | Even a correct answer fails if the worker can read unrelated files or connect to a socket. |

## Review before adoption

1. **Scope and client behavior.** Review the [proposed Attach behavior](../../../openspec/changes/p2a-public-hosts/specs/host-chat/spec.md). The recommendation preserves the OpenAI error envelope and adds typed details. The parity claim covers only reviewed synthetic cases based on pinned Splash source and a real isolated UAR run. Broader document ingestion, OCR and Python comparisons are excluded.
2. **Evidence.** The [fixture manifest](fixture-manifest.json) records proposed inputs. Freeze independent expected bytes, tokens, masks, reasoning boundaries, pixels, pattern triggers and timing tolerances. Review and bind the actual bundle digests. [Calibration](calibration.json) covers the examples only.
3. **Environment.** Confirm the model and processor, UAR `06c7a0e5` with Liter `0c0376b`, local tool permissions, confined worker profile, observer access, isolation and resource headroom. Review dependency pins and features. Xberg version 1.5.5 remains a candidate.
4. **Limits.** Proposed ceilings are 900 minutes, 600 tool calls, stop at the first failure, up to three separately authorized repairs and two no-progress cycles. No execution or budget approval is implied.

## Boundary

The proposed 23 commands cover preflight, builds and checks, eight scenarios with paired controls, and a final vendor check. All 39 named control rejections must be observed independently. A missing required trigger blocks the affected claim. Preserve the first failure and skip all remaining work until authorized. No behavior verdict exists for Phase 2a.

Refresh the manifest references and contract digest after final review. Adoption requires a separate owner decision. Plan, implementation and the one authorized B4 run remain separate steps.
