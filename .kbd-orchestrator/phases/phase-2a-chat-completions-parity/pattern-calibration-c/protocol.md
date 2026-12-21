# Additional C-only calibration · fixed before observation

The owner authorizes one bounded series for cumulative pattern CPU against the unbound Phase 2a draft at 82943a8. Decide whether several distinct real matches in one validation can demand more CPU than a tightened operator budget, with a known remaining search. No default exhaustion, product, model or active interruption claim. No A, B, D, Python, application, acceptance or clock manipulation. Disclose both calibration exceptions at closure.

## Schedule

- Use the first series' verified scratch lock, Rust 1.100.1, offline release, jsonschema 0.67.0 with the same two regex dispatch wrappers. Separate source, one target writer, 300 s build limit. Store raw CPU and monotonic elapsed time per call. Exclude setup, observer bookkeeping and work between matches. Observe a valid instance through validator_for and is_valid without any actual timeout.
- One process, 20 s external deadline, 15 s CPU limit and monitored 512 MiB resident cap. Abort on process or clock errors, invalid instances or resource violations. No retries, replacements or extra series. Preserve all observations.
- First take five groups of 16 blank observations. Then use (items, ASCII length) pairs (6,4096), (8,4096), (6,8192), (8,8192) in that order. Six validations each, one uninstrumented inner warm-up then five observed. At most 24 C validations, 140 measured searches expected. Every array has exactly the specified number of strings, one repeated lowercase letter per element in order from a, b, c onward. Each item has equal minimum and maximum length and the anchored pattern ^[a-z]+$. No duplicates. Maximum compact JSON size 65,561 bytes. No content in measurement logs.

## Selection rule

Compute in nanoseconds. Let R be thread CPU clock resolution and H the greater of 500 ns and twice the largest blank group mean rounded up plus 2R. For a measured CPU delta x, use the interval from max(0, x − H) to x + 2R. These are conservative selection estimates, not error guarantees. Record outliers and the separate warm-up CPU. Reject a candidate if R exceeds 100 ns, H exceeds 1 µs, any observed count differs, a search reaches 50 ms elapsed or any lower bound is zero.

Consider positive integer microsecond budgets through 25,000, with the elapsed limit left at 50 ms. For all five samples require the full lower sum at least twice the budget. Require every search upper CPU bound below budget. Require the same crossing ordinal k in every sample, at least two and strictly before the end. Require the upper sum through k−1 at least 250 ns below budget and the lower sum through k at least 250 ns above. The actual complete traversal must include search k+1. Prefer the smallest passing compact document, then the greatest minimum distance to either crossing boundary, then the lower budget. If none qualify keep C blocked.

At adoption require owner review of exact bytes, context, grammar, token allowance, observer independence and timing uncertainty. At B4 require actual matching-only CPU attribution, prior and current sums independently clear of the threshold, no next search, safe failure and immediate recovery. Never use scratch intervals to certify a live crossing.
