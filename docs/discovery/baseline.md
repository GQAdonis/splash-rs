# Native baseline on the target Mac

| | |
|---|---|
| **Status** | Implemented, incomplete. Load times, one prefill time and vision parity are measured. Decode speed is not: every decode run failed. |
| **Date** | 2026-12-19 |
| **Machine** | Apple M1 Max, 64 GB, 32 GPU cores, macOS 27.3 |
| **Engine** | Splash fork at `4e1b206cf26bef6f6b897a04bb91c05f39651b55`, build id `src-482f2330…4928` (`docs/decisions/0001-toolchain.md`) |
| **Evidence** | `docs/discovery/evidence/2026-12-19-native-reference/` |

## Scope

Travis decided on 2026-12-19 that Phase 0 takes a native reference only. The upstream Python server is not run. This baseline therefore holds only what upstream's native binaries measure. Time to first token through a server, and throughput at 1, 2, 4 and 8 concurrent clients, are not measured in this phase. They will be measured on the Rust service.

## Procedure

Run in `/Volumes/T7/Projects/references/splash`, with the models installed under `HF_HUB_CACHE=/Volumes/T7/models`, `HF_HUB_OFFLINE=1`, and the Claude Code plugin shim directories off `PATH`:

1. `make test-real MODEL=mlx-community/Qwen4-35B-A3B-4bit`: vision parity twice, then the runtime oracle five times.
2. `make test-performance-real MODEL=mlx-community/Qwen4-35B-A3B-4bit`: decode, partial-prefix and short-prompt benchmark, three samples.
3. `make benchmark-backend MODEL=mlx-community/Qwen4-35B-A3B-6bit`: the same benchmark binary on the 6-bit file.

Close other applications first. The oracle needs the whole of the weights in memory and has no production memory guard.

## Results (measured)

| Measure | 4-bit | 6-bit |
|---|---|---|
| Weights on disk | 31,424,968 KiB | 44,973,632 KiB |
| Weights the oracle needs in memory | 31,085 MiB | not run |
| Routed experts held in memory | 17,281 MiB | 24,961 MiB |
| PLE table left on the SSD | 10,986 MiB | 15,869 MiB |
| Weight load time | 44.34 s, 40.08 s | 60.90 s |
| Prefill, 2048 tokens, warm-up sample | 2382.91 ms wall (about 859 tokens per second) | not reached |
| Decode speed | not measured: the run failed | not measured: the run failed |
| Vision parity with upstream's fixture | PASS, with and without Metal validation | not run |
| Runtime precision chosen | KV int8, cached states int8, activations bf16, 16-bit projections as Q8_0 | the same |

## Failures (measured)

- Runtime oracle, 4-bit, first run: stopped before loading. The weights need 31,085 MiB and macOS had 25,704 MiB available.
- Runtime oracle, 4-bit, second run: loaded, then stopped: "the memory governor refused 86 MiB for an allocation under macOS's critical memory pressure".
- Runtime oracle, 4-bit, third run: no memory refusal; 42 checks PASS, then FAIL: "production B4 replay: prompt ended right after prefill".
- Decode benchmark, 4-bit, three runs: "decode throughput request did not produce exactly 64 tokens".
- Decode benchmark, 6-bit: memory claims reported short, then "decode throughput batch used the wrong physical width".

## Not measured

- Decode speed, at any prompt length.
- Prefill at 32K and 128K tokens, and the display-stall check at those lengths.
- Cached time to first token and concurrent throughput (server-level; see Scope).
- Any 6-bit result beyond load time, so Decision 2 (6-bit as the baseline) has no speed evidence.

## Decode correctness (measured, third oracle run)

The third oracle run passed 42 checks before its one failure. The passing checks include decode: `decoded_index` over 4158 tokens, batched lanes at widths 2 to 4, branched paths, mixed steps, cold cache hits and reply-state resume. So the engine decodes on this Mac and its batched results agree with its single-lane results within the oracle's bounds.

## The uncomfortable thing

Upstream's own oracle still fails on this Mac. Its "production B4 replay" section stops because the model ends the sequence straight from prefill on the test's prompt, and the decode benchmark fails three times in a way consistent with the same early stop. Whether this is the 4-bit file, the test's prompt, or the fork's M1 path is unverified. No decode speed was measured, so the Rust server in Phase 1 has no speed figure to be compared with, and it may meet the same early stop on some prompts.

The 6-bit file loads but reported memory shortfalls on a 64 GB Mac with other applications open. Whether it can serve as the baseline on this machine is unverified.

## Phase 1 streaming baseline · 2026-12-20

One CHAT-1 request through `rustysplashd` returned HTTP 200, 44 content chunks and one done marker. Qwen4-35B-A3B 4-bit reached the requested 128-token limit. These are the engine timings carried by the stream on candidate `137012f`.

| Interval | Count | Time | Rate |
|---|---:|---:|---:|
| Start to first token | 50 prompt tokens | 301,998 µs | 165.56 prompt tokens/s |
| First token to completion | 127 more tokens | 2,169,806 µs | 58.53 subsequent tokens/s |
| Engine arrival to completion | 128 output tokens | 2,472,819 µs | 51.76 output tokens/s |

The first output token ends prefill. Dividing the full completion count by the decode interval instead gives 58.99 tokens/s. Neither timing measures client time to first token.

The Apple M1 Max had 64 GB of unified memory. The operator reported closing other applications before acceptance. The run recorded no memory pressure, swap or resident size measurements. A single request cannot establish sustained speed, concurrency or parity with upstream. The native reference above still lacks a comparable decode measurement.

See the [timing record](evidence/2026-12-20-p1-boundary/b5-2-016f4a8f/scn-chat-1/chat-1.json), [scenario receipt](evidence/2026-12-20-p1-boundary/b5-2-016f4a8f/scn-chat-1/receipt.json) and [engine timing fields](../../crates/splash-protocol/src/event.rs).
