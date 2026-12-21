# Phase 2a · Adoption review for Travis James

**Review draft only.** A user asks UAR for conditions at Vale Orchard. The local lookup must identify Juniper Ward, the weather call must use that lookup’s actual ID, and the user must see the district, 17 °C and usage reconciled across turns. A convincing answer without the two receipts fails. The second job checks that Vale identifiers and results cannot carry over.

Read the [specification](specification.md), [contract matrix and command order](adopted-contract.json) and [fixture manifest](fixture-manifest.json) together. KBD uses the filename adopted-contract.json for drafts too. The canonical binding, plan revision and adoption digest are unset.

## What to review first

1. **Adoption is blocked pending review.** The [additional C measurements](pattern-calibration-c/report.md) support six 4,096-letter strings and a 3 µs CPU budget. In five observations the estimated crossing came after search two. At B4 the third must never start. Review the [profiles](fixtures/pattern-profiles.json) for independent CPU precision, model and grammar limits, and recovery under the same settings. The [first series](pattern-calibration/report.md) still informs B’s proposed 10 µs deadline. Its live interruption remains unproven. Keep both challenges and both recoveries outside the 50. Preserve the 50 ms and 10 s defaults without claiming their exhaustion.
2. **Dependency choices.** The [pin proposal](proposed-pins.toml) records four candidate pins for [exact version and feature review](dependency-review.md). Decision 632 approves base64 0.23.1 and sha2 0.11.3. No effective dependency graph, API compatibility or native dependency closure has been established. Xberg enables additional image functionality internally. Public inputs remain limited to JPEG, PNG, WebP, GIF and inline PDF.
3. **Independent inputs.** Inspect the files below, particularly text, exact pixel digests, mask alternatives, the two sets of tool IDs and the timing assumptions. None of the proposed fixture bytes have owner acceptance yet. An ordinary renderer can disagree by a single edge pixel. The bound comparison is exact.

## What decision 631 covers

- Keep all eight scenarios and their mandatory safety conditions. Limit parity to the reviewed synthetic inputs and actual isolated client journey. Exclude Python capture, OCR, Office, public serving and performance claims.
- Preserve message, type and code plus applicable typed engine and retry details. Queue saturation remains HTTP 503 frontend_overloaded and EngineBusy in both Rust modes.
- Consider llguidance 1.8.0, jsonschema 0.67.0, image 0.25.10 and xberg-native-pdf 1.5.5. Keep Xberg in a separate confined worker with no unrelated reads, network or in-process fallback. Require 64 MiB and 64 pages per request, 1,048,576 pixels per page, 1 GiB supervised memory, 64 MiB worker output and at most 30 seconds clipped to the request deadline.
- Use the M1 Max 64 GB reference profile, macOS 27.3, Rust 1.100.1, Qwen4-35B-A3B 4-bit with DFlash2 and vision, immutable Splash 4e1b206c and isolated UAR 06c7a0e5 with Liter 0c0376b. Preserve one engine load at a time. Only the local place and weather tools may run. Do not change the sibling checkout.
- Prepare independent references. Accept sequential live tool delivery and require a separate interleaved compatibility input. Never substitute fixture output for the real client.
- Apply 900 minutes and 600 calls cumulatively from implementation, stop at the first unexpected failure, allow at most three individually authorized repairs and stop after two no-progress cycles. Keep B4 once and B5 by specific authorization. The prospective packet retains all eight scenarios and 23 commands. This draft proposes 42 named control rejections within the same commands. They include a live call mislabeled as stop, reasoning in tool arguments and a C trace using the wrong clock. Elapsed time and CPU can cross on the very same search. Require independent evidence of the actual clock and accumulator. Closure also requires cleanup and completed-phase review.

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

[Fixture checksums](fixtures/SHA256SUMS) cover the data under fixtures. The manifest binds this index, the [first index](pattern-calibration/SHA256SUMS), the [C index](pattern-calibration-c/SHA256SUMS) and the pin proposal. The normalized contract digest excludes only the two adoption-managed identity fields. Any revision to those inputs requires recalculation before adoption.

| Review artifact | SHA-256 |
| --- | --- |
| Normalized contract | `f15683e9e66a28b1535cda616723f3a834f522770fbebeaec143244dc16dd32d` |
| Fixture manifest | `494b29cc5f7636e1ce07c7b5f5ade212469d130d93492d8902355231280a227e` |
| 25-file fixture index | `9159169646fe73dec491ba55aa9ac683d1141d497372fcab1ef3efac0c2353ea` |
| Proposed pins | `ad576add6d5e68a421caf742132c989d375e873c465bef2c68fb5db28f9dfd27` |
| OpenSpec changes | `3c93d5f88000d46fdea75723371a47a8351ce88ebccfbbefa0284e86eeb87e89` |
| Calibration index | `4be50f7f1122c77021e3120a8b48c52dbe8f75bafdb6ef136cdafb6beb66cb42` |
| Additional C index | `6bbbc61ea2c6db305442d620d43eacbf0a411f5d0ba3dad88c29e497b0067c8f` |

Decisions 634 and 636 end exceptions 633 and 635. Disclose both at closure. See the [C review](review/spec/timeout-c/findings.json), [timeout review](review/spec/timeout/findings.json), [earlier review](review/spec/adoption/findings.json) and [handoff](handoffs/spec.handoff.json). Reviews used isolated contexts on the same model. The [resolution](review/contract/resolution.md) records the scope and limits of each review. No further calibration, adoption, Plan, product changes, acceptance, inference or release is authorized.
