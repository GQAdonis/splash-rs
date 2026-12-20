# Native reference runs, 2026-12-19

Raw output of upstream's native test and benchmark binaries on the engine built today, run by Claude Code in `/Volumes/T7/Projects/references/splash`. No Python server was started (decision `KBD-SCOPE-phase-0-discovery-native-reference-only`). Nothing here is edited. These are discovery runs, not the phase's boundary run.

- Environment: `HF_HUB_CACHE=/Volumes/T7/models`, `HF_HUB_OFFLINE=1`, plugin shim directories off `PATH`. Machine: Apple M1 Max, 64 GB, macOS 27.3. Other applications were open; swap in use was 12.6 GB to 16.2 GB.
- Each run has `<name>.log`, `.started`, `.finished` and `.exit`.

| Run | Command (make target, MODEL) | Exit | Result |
|---|---|---|---|
| `test-real-4bit` | `test-real`, Qwen4-35B-A3B-4bit | 2 | Vision parity PASS twice. Runtime oracle FAIL before load: weights need 31085 MiB, macOS had 25704 MiB available. |
| `benchmark-backend-4bit` | `benchmark-backend`, 4-bit | 2 | Weights loaded in 44.34 s. FAIL: "decode throughput request did not produce exactly 64 tokens". |
| `benchmark-backend-6bit` | `benchmark-backend`, 6-bit | 2 | Weights loaded in 60.90 s. Memory claims reported short. FAIL: "decode throughput batch used the wrong physical width". |
| `test-real-4bit.run2` | `test-real`, 4-bit | 2 | Vision parity PASS twice. Runtime oracle FAIL: "the memory governor refused 86 MiB for an allocation under macOS's critical memory pressure". |
| `test-performance-real-4bit` | `test-performance-real`, 4-bit | 2 | Weights loaded in 40.08 s. Prefill warm-up of 2048 tokens: 2382.91 ms wall. FAIL at the first decode sample: "did not produce exactly 64 tokens". |

## What this does and does not show

- Measured: the engine loads both Qwen4 files on this Mac and creates its pipelines; the vision encoder matches upstream's fixture; a 2048-token prefill completes.
- Not shown: that decode produces correct tokens here. The runtime oracle never completed a check, both times for memory reasons, and the decode benchmark failed three times.
- The benchmark's failing condition is one of three (request not completed, a failure recorded, or a token count other than 64). The log does not say which. Its cause is unverified.

## Third oracle run (2026-12-19, 20:37 to 20:50 UTC)

Owner instruction: one more run only. Other applications were still open; swap in use was 15.2 GB before and 17.3 GB after, and macOS reported 82% memory free before and 62% after (`test-real-4bit.run3.memory-before.txt`, `.memory-after.txt`).

| Name | Target | Exit | Result |
|---|---|---|---|
| `test-real-4bit.run3` | `test-real`, Qwen4-35B-A3B-4bit | 2 | Vision parity PASS twice. Runtime oracle ran 42 checks to PASS, 2 SKIP, then FAIL: "production B4 replay: prompt ended right after prefill". |

- Measured: no memory refusal this time. The oracle's decode checks pass on this Mac, among them `decoded_index` (4158 tokens), `batched_lanes_reordered`, `branched_paths_match_chains`, `mixed_step_matches_lanes_alone`, `cache_hit_cold` and `reply_state_cold`.
- Measured: the oracle stops at its "production B4 replay" section. Read from `dev/tests/engine/model_runtime_oracle_test.mm` line 720: that message means the prefill step itself returned output tokens, so the test's prompt ended the sequence before any decode cycle.
- Unverified: why. The decode benchmark's failure ("did not produce exactly 64 tokens") is consistent with the same early stop, but that link is an inference and nothing run here confirms it. Sections after "production B4 replay" did not run.
