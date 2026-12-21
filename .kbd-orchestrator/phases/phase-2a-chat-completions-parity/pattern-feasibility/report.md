# SCHEMA-1 interruption and measurement feasibility

**B missed its original 10–11 µs requirement in every round.** The 1 µs monotonic resolution gave a ±2 µs guard under the [fixed protocol](protocol.md). Even a centered interval could not fit a 1 µs window. The observed signal request times were 12 µs. Handler entry ranged from 19 to 34 µs. The worker exited through the handler before recording any normal return, five times. This supports a cancellation mechanism. It cannot establish the original deadline precision.

**Owner decision requested.** Keep the 10 µs logical deadline and the original 65,536-letter input. As a prospective B4 criterion, require the request interval wholly inside 10–16 µs from dispatch and effective interruption no later than 40 µs from dispatch with uncertainty included. The largest guarded upper observations were 14 and 36 µs. The initial proposal rounded those up to 15 and 40 µs. Review exposed a precision problem. At 1 µs resolution, the only representable request times fitting 10–15 µs with the ±2 µs guard are 12 and 13 µs. Neither permits any further symmetric error. The revised 10–16 µs proposal leaves up to 1 µs additional symmetric margin at a reading of 13 µs. The observed 12 µs readings still have no lower-side margin. Require a justified live error budget. If the interval straddles a limit, block the claim unless independent evidence proves a failure. They were chosen after measurement. They are neither independent validation nor authority to extend the logical deadline. Do not accept a completed late result. The same production matcher must actually stop before a normal return, with 25 ms cumulative CPU remaining unexhausted. A wakeup, attempted signal or missing return alone cannot establish that. No replay or replacement of these rounds.

## B observations

All times are elapsed microseconds from the recorded dispatch. The request timestamp immediately precedes the signal call. Handler entry is the first clock read inside the handler. It is separate from process reaping. Times include scheduling effects. In round three, delivery was later than the earlier series' fastest complete search. No previous measurement can establish whether a later request is still in a search.

| Round | Request | Guarded request | Handler entry | Guarded entry | Normal return recorded | Original window met |
| --- | ---: | --- | ---: | --- | --- | --- |
| 1 | 12 | 10–14 | 19 | 17–21 | no | no |
| 2 | 12 | 10–14 | 20 | 18–22 | no | no |
| 3 | 12 | 10–14 | 34 | 32–36 | no | no |
| 4 | 12 | 10–14 | 21 | 19–23 | no | no |
| 5 | 12 | 10–14 | 22 | 20–24 | no | no |

The dispatch marker precedes the regex call. The return marker follows it. The timestamps and child status show an actual targeted interruption inside this bracket. They cannot exclude preemption in the few instructions on either side of the call. The observer shares a process with the matcher. At B4 a proven normal return without interruption after activation is FAIL even with HTTP 500. Require independent evidence of active matcher work at the deadline, interruption within that work, the exact failure classification, cleanup and recovery. Do not use a bracket alone as proof.

## Matching-thread CPU

All five C workers stopped at the second update. The first upper bound was at most 2,306 ns and the first two lower bounds summed to at least 3,430 ns. Each charge fell within the estimated matching interval. The two corrected outer estimates independently placed the crossing on the second search in every round. No third search began. The A input fit the 3,000 ns threshold in every estimate. A ran before C. No D request, HTTP response or service recovery was observed.

| Round | A interval | C first interval | C second interval | Lower sum | Actual charges | Total | Outer estimate total |
| --- | --- | --- | --- | ---: | --- | ---: | ---: |
| 1 | 2020–2235 | 1979–2194 | 1978–2193 | 3957 | 2091 + 2091 | 4182 | 4173 |
| 2 | 2299–2746 | 2105–2306 | 2007–2204 | 4112 | 2219 + 2094 | 4313 | 4301 |
| 3 | 1999–2179 | 1956–2173 | 1956–2136 | 3912 | 2086 + 2045 | 4131 | 4098 |
| 4 | 1993–2175 | 1993–2175 | 1994–2176 | 3987 | 2086 + 2086 | 4172 | 4173 |
| 5 | 1744–2113 | 1715–2093 | 1715–2093 | 3430 | 2006 + 2006 | 4012 | 3962 |

All values in this table are ns. CPU resolution was 42 ns. For each blank group and clock pair take the mean of 16 calls. Correct the point charge by subtracting the rounded median group mean. For each pair subtract the ceiling of the largest mean and another 84 ns for the lower bound. Subtract the floor of the smallest mean and add 84 ns for the upper bound. Use the smaller lower and larger upper across pairs. All observed C calls also stayed below 50 ms including the elapsed guard.

The inner nix and enclosing libc reads both use CLOCK_THREAD_CPUTIME_ID. The two paths share a clock and can share systematic error. Group means cannot establish a worst-case error bound. This mechanism estimates feasibility only. B4 still needs independent attribution of actual budget inputs and charges. The wrong-clock control remains mandatory.

## Static checks

| Profile | Compact bytes | Tokens | Proposed completion allowance | Prompt reserve | Round trip | Grammar |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| A and D | 4,098 | 514 | 6,146 | 4,096 | exact | valid, compiled |
| B | 65,538 | 8,194 | 67,586 | 4,096 | exact | valid, compiled |
| C | 24,595 | 5,127 | 26,643 | 4,096 | exact | valid, compiled |

The allowance is compact reference bytes plus 2,048 tokens, a conservative proposed envelope for these exact targets only. D reuses A. Every allowance plus the reserve fits the [recorded 524,288-token engine context](../../../../docs/discovery/evidence/2026-12-21-p1-boundary/b5-3-016f4a8f-refresh/scn-proto-1/stdout.txt). The reserve is an assumption. Require the actual rendered prompt and effective completion allowance to fit the live context. Whitespace, escaping or different generated strings can change the token count.

LLGuidance 1.8.0 validated and compiled the no-thinking output grammar with the pinned whitespace policy and no live token environment. Tokenizers 1.0.0 separately round-tripped the compact targets using the reviewed tokenizer. This establishes neither live token masks nor exact generation. The broad lowercase pattern permits the model to choose the wrong letters. A missing exact target cannot count as activation.

## Provenance and limits

One invocation exited 0. Static work took 0.62 s and timing took 0.15 s. Reported maximum resident sizes were 224,346,112 and 5,242,880 bytes. Short-lived descendants can fall between monitor samples. See [static resource data](static-resource.txt), [timing resource data](timing-resource.txt), [original profiles](profiles-at-run.json), [input hashes](inputs.sha256), [static observations](static.csv), [raw timings](observations.csv) and [source record](reproduction.md). The isolated timing build emitted four unsafe-code warnings on the documented clock, signal, write and exit boundaries. No production mechanism is selected by this experiment.

Raw timing rows begin with round and kind. B records exit code, resolution, dispatch, request, receipt and normal-return timestamp, all times in ns with zero for absent events. Code 40 is handler exit and 41 is normal return. Clock rows record CPU then monotonic resolution. Blank rows give group, inner, outer and elapsed durations. A and C rows give ordinal, inner, outer, elapsed, charge and total. End records CPU worker exit, 42 for budget exhaustion and 43 for full traversal. All 430 rows are retained.

Revision 638 records the approved scope. Decision 640 closed the sole exercise authorized by 639. Disclose 633, 635 and 639 at closure. No authorization remains to run calibration, accept, adopt, plan or implement.
