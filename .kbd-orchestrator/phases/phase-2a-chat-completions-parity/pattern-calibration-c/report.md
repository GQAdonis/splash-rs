# Cumulative CPU fixture · 21 December 2026

**Proposed for review.** Use six strings of 4,096 identical letters each, one letter per string from a through f. Keep the 50 ms individual limit and tighten matching-thread CPU to 3 µs for this validation. The estimate crosses after search two in all five observations. A validator that resets its CPU counter every search could wrongly deliver the answer. At B4 it must stop before search three, return HTTP 500 output_validation_failed and serve the recovery request under the same settings.

This is a selection result only. All scratch searches ran to completion. No interruption, recovery, model output or service behavior was observed. A cold matcher may exceed 3 µs on its very first call. If that happens it cannot demonstrate cumulative enforcement. The default remains 10 seconds.

## Evidence and selection

[Decision 635 protocol](protocol.md) fixed the schedule and selection rule before measurement. Decision 636 closes this exception. The [first series](../pattern-calibration/report.md) could not separate short key searches from clock cost. This isolated run used the same dependency identities and fewer, longer subjects. See the [driver and commands](reproduction.md), [input hashes](inputs.sha256), [raw timing rows](samples.csv) and [process record](resource.txt). Disclose both exceptions at closure.

One release process exited 0 in 0.13 s with 5,160,960 bytes peak RSS. Offline compilation took 2m 15s separately. The CSV contains 249 data rows. Ordinal zero reports the outer validation and sample zero is a warm-up with inner timing off. Items zero denotes a blank group with a zero placeholder for its outer row. There were five groups of 16 blank calls, four warm-ups, 20 measured validations and 140 measured searches. No sample was replaced.

All times below are nanoseconds. The five mean blank CPU costs were 226.625, 221.3125, 216.0625, 213.5625, 213.8125. With reported resolution R = 42, the protocol uses H = max(500, 2 × ceil(226.625) + 84) = 538. Each measured CPU duration x contributes a selection interval [max(0, x − 538), x + 84]. The largest individual blank was 417 ns. Group means do not bound every timing error.

| Count × length | JSON bytes | Warm-up CPU | Max elapsed per search | Largest CPU upper | Least total lower | Eligible budgets | Best µs | Crossing search | Minimum margin |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 6 × 4096 | 24595 | 53083 | 2125 | 2417 | 10314 | 1 | 3 | 2 | 424 |
| 8 × 4096 | 32793 | 17375 | 2084 | 2376 | 13696 | 1 | 3 | 2 | 424 |
| 6 × 8192 | 49171 | 26083 | 4167 | 4459 | 22439 | 4 | 6 | 2 | 1466 |
| 8 × 8192 | 65561 | 34209 | 4167 | 4418 | 29987 | 6 | 6 | 2 | 1506 |

The smallest eligible compact document wins under the fixed rule. The longer cases had greater margins but double the string length. No default-limit comparison is implied. Every search in the selected array had an estimated CPU upper below 3,000 ns and each validation's estimated total lower exceeded 6,000 ns.

| Observation | First upper | First two lower | Full six lower | Search three observed in scratch |
| --- | ---: | ---: | ---: | --- |
| 1 | 2376 | 3466 | 10356 | yes |
| 2 | 2375 | 3465 | 10396 | yes |
| 3 | 2376 | 3508 | 10398 | yes |
| 4 | 2376 | 3466 | 10314 | yes |
| 5 | 2334 | 3424 | 10314 | yes |

The largest first upper was 2,376 ns. The smallest first-two lower was 3,424 ns. Both clear 3,000 ns by at least the required 250 ns. The narrower margin was 424 ns. The compact JSON has 24,595 bytes including quotes, commas and brackets. Token count and grammar reachability are separate questions.

## What would invalidate the claim

Before adoption review the [profile and exact generation recipe](../fixtures/pattern-profiles.json), grammar, context and completion allowance, and the independent observer's uncertainty model. At B4 use actual per-request intervals with justified clock, sampling and observer error bounds. Never reuse the scratch correction as measured live error. A timer that charges instrumentation could produce the right HTTP error for the wrong reason. An unobserved or ambiguous crossing stays BLOCKED. A proven crossing followed by another search or a successful answer is FAIL. The recovery request has to fit this same 3 µs budget with fresh accounting.
