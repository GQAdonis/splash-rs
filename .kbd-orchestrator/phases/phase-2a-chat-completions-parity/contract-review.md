# Phase 2a · Adoption review for Travis James

**Review draft only.** A user asks UAR for conditions at Vale Orchard. The local lookup must identify Juniper Ward, the weather call must use that lookup’s actual ID, and the user must see the district, 17 °C and usage reconciled across turns. A convincing answer without the two receipts fails. The second job checks that Vale identifiers and results cannot carry over.

Read the [specification](specification.md), [contract matrix and command order](adopted-contract.json) and [fixture manifest](fixture-manifest.json) together. KBD uses the filename adopted-contract.json for drafts too. The canonical binding, plan revision and adoption digest are unset.

## What to review first

1. **Adoption is blocked.** Read the [single calibration series](pattern-calibration/report.md) and [workloads](fixtures/pattern-profiles.json). At B4 require success at the 50 ms and 10 s defaults. For B, review the proposed 10 µs deadline on a 65,536-character search and whether live interruption can be measured before normal return. For C, leave the CPU limit unset until a different workload separates matching from clock overhead. Require a healthy search after each interruption. No case may be waived, counted among the 50 or treated as evidence of exhausting production defaults.
2. **Dependency choices.** The [pin proposal](proposed-pins.toml) records four candidate pins for [exact version and feature review](dependency-review.md). Decision 632 approves base64 0.23.1 and sha2 0.11.3. No effective dependency graph, API compatibility or native dependency closure has been established. Xberg enables additional image functionality internally. Public inputs remain limited to JPEG, PNG, WebP, GIF and inline PDF.
3. **Independent inputs.** Inspect the files below, particularly text, exact pixel digests, mask alternatives, the two sets of tool IDs and the timing assumptions. None of the proposed fixture bytes have owner acceptance yet. An ordinary renderer can disagree by a single edge pixel. The bound comparison is exact.

## What decision 631 covers

- Keep all eight scenarios and their mandatory safety conditions. Limit parity to the reviewed synthetic inputs and actual isolated client journey. Exclude Python capture, OCR, Office, public serving and performance claims.
- Preserve message, type and code plus applicable typed engine and retry details. Queue saturation remains HTTP 503 frontend_overloaded and EngineBusy in both Rust modes.
- Consider llguidance 1.8.0, jsonschema 0.67.0, image 0.25.10 and xberg-native-pdf 1.5.5. Keep Xberg in a separate confined worker with no unrelated reads, network or in-process fallback. Require 64 MiB and 64 pages per request, 1,048,576 pixels per page, 1 GiB supervised memory, 64 MiB worker output and at most 30 seconds clipped to the request deadline.
- Use the M1 Max 64 GB reference profile, macOS 27.3, Rust 1.100.1, Qwen4-35B-A3B 4-bit with DFlash2 and vision, immutable Splash 4e1b206c and isolated UAR 06c7a0e5 with Liter 0c0376b. Preserve one engine load at a time. Only the local place and weather tools may run. Do not change the sibling checkout.
- Prepare independent references. Accept sequential live tool delivery and require a separate interleaved compatibility input. Never substitute fixture output for the real client.
- Apply 900 minutes and 600 calls cumulatively from implementation, stop at the first unexpected failure, allow at most three individually authorized repairs and stop after two no-progress cycles. Keep B4 once and B5 by specific authorization. The prospective packet retains all eight scenarios and 23 commands. This draft proposes 41 named control rejections within the same commands. The two additions check a live call mislabeled as stop and reasoning in tool arguments. Closure also requires cleanup and completed-phase review.

## Evidence map

| Case | Review input | What must still happen at the boundary |
| --- | --- | --- |
| AGENT-1 | [Two jobs and two refusal controls](fixtures/agent.json) | Observe actual provider, local executions, result links, usage and session isolation. |
| TOOL-1 | [Request and token references](fixtures/tokenizer/index.json), [alternating SSE](fixtures/tool-interleaved.sse), [indexed results](fixtures/tool-expected.json) | Require two real calls, honest indexed replay and C3/A9 across adjacent reads. Separately require correct Attach decoding of the alternating stream. |
| SCHEMA-1 | [Cohort, schema and branch rows](fixtures/schema.json), [A, B, D, C, D](fixtures/pattern-profiles.json) | Check 50 natural completions at width four, independent masks and host deadlines. Missing activation cannot count as a pass. |
| THINK-1 | [History renders and channel boundaries](fixtures/tokenizer/index.json) | Observe live private delimiter reads before projection and correct client channels in both response modes. |
| WIRE-1 | [Wire and error expectations](fixtures/wire.json) | Correlate prefix, reasoning, active and inactive draft counts with the same engine turns. |
| MEDIA-1 | [Media index](fixtures/media/index.json), [vector document](fixtures/media/pages.pdf), [first](fixtures/media/page-1.png) and [second](fixtures/media/page-2.png) reference pages | Match fresh engine transfers, exact RGB, text, resource bounds, confinement denials and cleanup. |
| LIMIT-1 | [Pressure profiles and retained bytes](fixtures/limits-host.json) | Synchronize actual reservations, deadlines and recovery. |
| HOST-1 | [Shared request references and deadlines](fixtures/limits-host.json) | Check both public host modes, ownership, typed errors, priority, salt and cancellation. |

## Identity and authority

[Fixture checksums](fixtures/SHA256SUMS) cover the data under fixtures. The manifest binds this index, the [calibration index](pattern-calibration/SHA256SUMS) and the pin proposal. The normalized contract digest excludes only the two adoption-managed identity fields. Any revision to those inputs requires recalculation before adoption.

| Review artifact | SHA-256 |
| --- | --- |
| Normalized contract | `4baee5f2b841627983997f2ae6913eeebb257a10f3665d36aff12ded7ede0da7` |
| Fixture manifest | `db6b4364c4e219cc2cbcebccec192bf134dff5777a7742eb3c0f41cdeb0663e3` |
| 25-file fixture index | `2b798343b2c0f65c51194ff40d98487e38458cde00d878cae0c410809ea7c5f8` |
| Proposed pins | `ad576add6d5e68a421caf742132c989d375e873c465bef2c68fb5db28f9dfd27` |
| OpenSpec changes | `078a2524c88cb58d719378626ebb50de155ee4ce39da349867d2cb39049f8de5` |
| Calibration index | `4be50f7f1122c77021e3120a8b48c52dbe8f75bafdb6ef136cdafb6beb66cb42` |

Decision 634 ends the one-time calibration authorized in 633. Disclose it at closure. See the [timeout review](review/spec/timeout/findings.json), [earlier review](review/spec/adoption/findings.json) and [handoff](handoffs/spec.handoff.json). Reviews used isolated contexts on the same model. The [resolution](review/contract/resolution.md) records the final precedence change after review. No further calibration, adoption, Plan, product changes, acceptance, inference or release is authorized.
