# Phase 2a · Adoption review for Travis James

**Review draft only.** A user asks UAR for conditions at Vale Orchard. The local lookup must identify Juniper Ward, the weather call must use that lookup’s actual ID, and the user must see the district, 17 °C and usage reconciled across turns. A convincing answer without the two receipts fails. The second job checks that Vale identifiers and results cannot carry over.

Read the [specification](specification.md), [contract matrix and command order](adopted-contract.json) and [fixture manifest](fixture-manifest.json) together. KBD uses the filename adopted-contract.json for drafts too. The canonical binding, plan revision and adoption digest are unset.

## What to review first

1. **Timing feasibility.** The [pattern profiles](fixtures/pattern-profiles.json) define bounded workloads, independent observations and proposed tolerances. A simple 4,096-character match may take far less than 50 ms. Even 512 keys against 64 patterns may consume much less than 10 seconds of matching CPU. Neither threshold is established by input size. The two enforcement checks stay mandatory. Resolve safe activation before adoption. A watchdog kill, an early refusal or a fast completion cannot establish enforcement.
2. **Dependency choices.** The [pin proposal](proposed-pins.toml) records four selected candidates and two supporting proposals. [Review the feature and provenance notes](dependency-review.md) before approving any exact pins. I recommend base64 0.23.1 for media decoding and sha2 0.11.3 for the required grid and pixel digest. These supporting direct dependencies are separate choices. No effective dependency graph, API compatibility or native dependency closure has been established. Xberg enables additional image functionality internally. Public inputs remain limited to JPEG, PNG, WebP, GIF and inline PDF.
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
| SCHEMA-1 | [Cohort, schema and branch rows](fixtures/schema.json), [three separate timing profiles](fixtures/pattern-profiles.json) | Check 50 natural completions at width four, independent masks and host deadlines. Missing activation cannot count as a pass. |
| THINK-1 | [History renders and channel boundaries](fixtures/tokenizer/index.json) | Observe live private delimiter reads before projection and correct client channels in both response modes. |
| WIRE-1 | [Wire and error expectations](fixtures/wire.json) | Correlate prefix, reasoning, active and inactive draft counts with the same engine turns. |
| MEDIA-1 | [Media index](fixtures/media/index.json), [vector document](fixtures/media/pages.pdf), [first](fixtures/media/page-1.png) and [second](fixtures/media/page-2.png) reference pages | Match fresh engine transfers, exact RGB, text, resource bounds, confinement denials and cleanup. |
| LIMIT-1 | [Pressure profiles and retained bytes](fixtures/limits-host.json) | Synchronize actual reservations, deadlines and recovery. |
| HOST-1 | [Shared request references and deadlines](fixtures/limits-host.json) | Check both public host modes, ownership, typed errors, priority, salt and cancellation. |

## Identity and authority

[Fixture checksums](fixtures/SHA256SUMS) cover the data under fixtures. The manifest binds this index and the pin proposal. The normalized contract digest excludes only the two adoption-managed identity fields. Any revision to those inputs requires recalculation before adoption.

| Review artifact | SHA-256 |
| --- | --- |
| Normalized contract | `076edab43e4a43e5f10b0e4cee1ec2e31481e9ce0690e854250e09de2612af8d` |
| Fixture manifest | `7c55006cc7cabd897e888beef10da78d0146fc4473348bf2c0da2b52ab7dd973` |
| 25-file fixture index | `a89590f0107cc461153877494482e73d9af64c13b69d462558a7520f5de65a9f` |
| Proposed pins | `16872de984a619082cd8b419786df5cbe68cef81be2fae86b7442ec940870a15` |
| OpenSpec changes | `328de3d19ffaca8e8af4a87c301987f4daeb91e9fe11b2c0eb3ef6608b4fba95` |

KBD decision 631 authorizes preparation. Review the [independent findings](review/spec/adoption/findings.json) and [handoff](handoffs/spec.handoff.json). No contract adoption, Plan, product changes, tests, inference, execution authority or release follows from this package.
