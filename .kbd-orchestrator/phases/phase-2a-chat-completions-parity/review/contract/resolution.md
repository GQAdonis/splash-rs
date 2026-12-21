# Phase 2a acceptance review resolution

Owner decision `KBD-SCOPE-phase-2a-spec-review-resolution` at revision 628 approved the [three corrections](../../specification.md#owner-approved-corrections) and Xberg. The [prior gate report](pre-resolution/findings.json) is preserved byte for byte from fe0fe79. The original [Spec findings](../spec/findings.json) remain unchanged.

The [focused packet](../spec/owner-resolution/packet.json) includes the revised contract, requirements, verification records and fixtures. A fresh context on the same model [confirmed the corrections](../spec/owner-resolution/findings.json). This confirmation covered the two critical findings on SCHEMA-1 and WIRE-1, the TOOL-1 warning and the Xberg confinement requirements in MEDIA-1. It did not repeat the general review or waive a finding.

The [revision 630 report](before-adoption-package/findings.json) matches that confirmation. Contract document lint with canonical task owners and no owner override returned `kbd-contract-lint: 8 scenario(s) clean (contract v2)`. The [review guide](../../contract-review.md) identifies the draft and outstanding prerequisites. No adoption or product verdict follows from this check.

## Pre-adoption package · Revision 631

The [initial review](../spec/adoption/round-1/findings.json) identified four gaps. The [second review](../spec/adoption/round-2/findings.json) confirmed the live stop distinction, tool finish reason, reasoning variants and request framing. It raised file ID and image limit coverage plus media type handling. The [last isolated confirmation](../spec/adoption/findings.json) found no outstanding critical issues and one warning on the combined JPEG work limit. The active report preserves that warning. The reviewers used fresh contexts on the same model. These were document reviews only.

The reviewed packet identified normalized draft d84003ec. After review, the final package corrects the media inventory count from ten to sixteen, names the combined scan-pixel ceiling explicitly across the design, tasks, requirements and comparator, and refreshes the affected digests. The existing fixture already required that check. The final wording was checked for consistency locally and has no separate reviewer verdict. See the [final identity table](../../contract-review.md#identity-and-authority). Keep the pattern activation and timing questions open before adoption.

## Timing review · Revision 634

The [first report](../spec/timeout/round-1/findings.json) found that a single search could satisfy the cumulative condition. The revised contract requires at least two positive contributions, every search independently under the cumulative ceiling and suppression of a known next search. The configuration table now checks each layer and every invalid class. The measurement report identifies the one 32,768-character observation above 20 µs.

The [second report](../spec/timeout/findings.json) confirmed the cumulative and measurement corrections. It found that an implementation taking the minimum across layers could pass a descending sequence. The [final fixture](../../fixtures/pattern-profiles.json) retains that sequence and adds increasing overrides below the hard limits. The second review covered normalized draft fddedb81. The added sequence and refreshed identities received local document checks only. Both reports used fresh contexts on the same model. The [earlier report](before-timeout/findings.json) remains available.

The review verdict concerns the document. It cannot supply the missing C workload or prove B can be interrupted. Keep adoption blocked.

## C-only calibration review · Revision 636

The [first C report](../spec/timeout-c/round-1/findings.json) found that elapsed time would produce the same apparent crossing as matching CPU in the selected array. The revised oracle requires independent evidence of the actual clock feeding the production counter, the matching-only deltas, both cumulative updates and the decision that suppresses the third search. A copy with only the clock source changed must fail as “wrong cumulative clock”. This adds a 42nd named rejection to the same command packet. The warning concerned the distinction between B and C. B must interrupt an active search. C checks immediately after each search before continuing.

The [earlier timeout review](before-timeout-c/findings.json) remains available. The confirmation scope is limited to those two corrections. The review used fresh contexts on the same model. The [initial confirmation](../spec/timeout-c/screen-rejected.json) lacked specific evidence for the local screen. See the [revised confirmation](../spec/timeout-c/findings.json). No report establishes actual interruption, observation precision, model reachability or recovery.

## Feasibility and timing proposal · Revision 640

The [first review](../spec/feasibility/round-1/findings.json) identified a race between normal completion and cancellation. After proven activation a normal return without interruption fails, including when HTTP 500 follows. The 10–15 µs proposal left no additional symmetric uncertainty margin on this clock. The replacement proposal uses 10–16 µs and requires active interruption by 40 µs. The [report](../../pattern-feasibility/report.md) preserves every missed original window. At the five observed 12 µs request readings the lower-side margin remains zero.

Three additional challenges keep HTTP 500 fixed and independently vary request timing, interruption timing and the active-work witness. The packet retains 23 commands. Only 42 rejections are approved. The proposed total is 45. The D clarification distinguishes correct exhaustion of a fresh tight budget from a failure to restore the service. It preserves the success requirement.

The [confirmation](../spec/feasibility/findings.json) addressed the four findings on draft 42264109. Both reviews used fresh contexts on the same model. See also the [prior C review](before-feasibility/findings.json). The new criteria remain subject to owner review. The isolated exercise supplies no acceptance verdict.
