# Phase 2a · Adoption review for Travis James

**Review draft only.** A user asks UAR for conditions at Vale Orchard. The local lookup must identify Juniper Ward, the weather call must use that lookup’s actual ID, and the user must see the district, 17 °C and usage reconciled across turns. A convincing answer without the two receipts fails. The second job checks that Vale identifiers and results cannot carry over.

Read the [specification](specification.md), [contract matrix and command order](adopted-contract.json) and [fixture manifest](fixture-manifest.json) together. KBD uses the filename adopted-contract.json for drafts too. The canonical binding, plan revision and adoption digest are unset.

## What to review first

1. **Review B before adoption.** All five cancellation requests missed the old 10–11 µs window. The [feasibility report](pattern-feasibility/report.md) records requests at 12 µs and signal handler entry at 19–34 µs. The [proposed B rule](fixtures/pattern-profiles.json) keeps the 10 µs logical deadline, requires a request within 10–16 µs and requires active interruption by 40 µs from dispatch. Both bounds include uncertainty. A late answer can never succeed. These are new tolerances chosen after measurement. A proven normal return after activation fails even if the service rejects the answer. A correctly rejected fresh D overrun leaves recovery blocked, with no retry. The old result stands.
2. **Review the remaining risks.** The [original series](pattern-calibration/report.md) and [C selection](pattern-calibration-c/report.md) are preserved. C stopped at the second charge in five rounds and A fit the tight CPU budget. Live CPU attribution and D recovery remain open. All three grammars compiled and exact targets round-tripped in the [static checks](pattern-feasibility/static.csv). Generated text, token masks and rendered prompts still require B4.
3. **Confirm the final identity.** Decisions 632, 637 and 638 approve the six [direct pins](proposed-pins.toml) and [features](dependency-review.md), A, C, D, the other independent references, worker restrictions and isolated environment. The pin file changed only in a status comment. The [original profiles](pattern-feasibility/profiles-at-run.json) preserve the input to the exercise. Review the revised B tolerances, D verdict clarification and three additional controls before deciding whether to bind the final digest. No further run is authorized.

## What decision 631 covers

- Keep all eight scenarios and their mandatory safety conditions. Limit parity to the reviewed synthetic inputs and actual isolated client journey. Exclude Python capture, OCR, Office, public serving and performance claims.
- Preserve message, type and code plus applicable typed engine and retry details. Queue saturation remains HTTP 503 frontend_overloaded and EngineBusy in both Rust modes.
- Decision 638 confirms llguidance 1.8.0, jsonschema 0.67.0, image 0.25.10 and xberg-native-pdf 1.5.5. Keep Xberg in a separate confined worker with no unrelated reads, network or in-process fallback. Require 64 MiB and 64 pages per request, 1,048,576 pixels per page, 1 GiB supervised memory, 64 MiB worker output and at most 30 seconds clipped to the request deadline.
- Use the M1 Max 64 GB reference profile, macOS 27.3, Rust 1.100.1, Qwen4-35B-A3B 4-bit with DFlash2 and vision, immutable Splash 4e1b206c and isolated UAR 06c7a0e5 with Liter 0c0376b. Preserve one engine load at a time. Only the local place and weather tools may run. Do not change the sibling checkout.
- Prepare independent references. Accept sequential live tool delivery and require a separate interleaved compatibility input. Never substitute fixture output for the real client.
- Apply 900 minutes and 600 calls cumulatively from implementation, stop at the first unexpected failure, allow at most three individually authorized repairs and stop after two no-progress cycles. Keep B4 once and B5 by specific authorization. The prospective packet retains all eight scenarios and 23 commands. Decision 638 approved 42 named control rejections. This revision proposes three more inside neg-schema-1 for a total of 45 with no new command. Keep HTTP 500 fixed and separately challenge a late request, late interruption and missing active-work evidence. They include a live call mislabeled as stop, reasoning in tool arguments and a C trace using the wrong clock. Elapsed time and CPU can cross on the very same search. Require independent evidence of the actual clock and accumulator. Closure also requires cleanup and completed-phase review.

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

[Fixture checksums](fixtures/SHA256SUMS) cover the data under fixtures. The manifest binds this index, the [first index](pattern-calibration/SHA256SUMS), the [C index](pattern-calibration-c/SHA256SUMS), the [feasibility index](pattern-feasibility/SHA256SUMS) and the pin proposal. The normalized contract digest excludes only the two adoption-managed identity fields. Any revision to those inputs requires recalculation before adoption.

| Review artifact | SHA-256 |
| --- | --- |
| Normalized contract | `42264109bea25ec769334329068e28e7b7b652efc92c2333a93ca2bb48c340c5` |
| Fixture manifest | `3279ec70d9348713c9a996bfa8209dce7856c4aa7fec0a0b204ae5be563d4884` |
| 25-file fixture index | `b682ee3056b53dd00ee96c7f4c5fe3351c604a0b7ba0960c2efe30e8b559e188` |
| Direct pins | `bdb8208aef110bc540248b63fbbb69c919fd5a67843aa010411bd45b5bc5c853` |
| OpenSpec changes | `b29eb70a1279a1f189a24cabb2eb9a9cb9f4176c1fa216088c3de09bf0f4f419` |
| Calibration index | `4be50f7f1122c77021e3120a8b48c52dbe8f75bafdb6ef136cdafb6beb66cb42` |
| Additional C index | `6bbbc61ea2c6db305442d620d43eacbf0a411f5d0ba3dad88c29e497b0067c8f` |
| Feasibility index | `d1a742a962dee2f0a8d92b2b1e1ba09b17b9629eb667e091f012de147042e960` |

Decisions 634, 636 and 640 close exceptions 633, 635 and 639. Disclose all three at closure. See the [feasibility review](review/spec/feasibility/findings.json), [C review](review/spec/timeout-c/findings.json), [timeout review](review/spec/timeout/findings.json), [earlier review](review/spec/adoption/findings.json) and [handoff](handoffs/spec.handoff.json). Reviews used isolated contexts on the same model. The [resolution](review/contract/resolution.md) records the scope and limits of each review. No further calibration, adoption, Plan, product changes, acceptance, inference or release is authorized.
