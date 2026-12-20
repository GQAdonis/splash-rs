# Metal kernel tests, 2026-12-19

Discovery run of upstream's `check-native-metal` on the engine built the same day. Raw output only; nothing here is edited. This is not the phase's boundary run of contract scenario SCN-ENGINE-1.

| File | What it is |
|---|---|
| `run.log` | Full stdout and stderr (2711 lines) |
| `run.exit` | Exit status of `make` (2) |
| `run.started`, `run.finished` | UTC start and finish times |

- Command: `make -C /Volumes/T7/Projects/references/splash check-native-metal`
- Run by Claude Code under method decision `KBD-METHOD-phase-0-discovery-86e3c1d9`, with the plugin shim directories off `PATH` (`python3` is pyenv's 3.11.3).
- Checkout commit: `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Machine: Apple M1 Max, macOS 27.3, Metal Toolchain 32023.922.4.
- Started 2026-12-19T14:53:07Z, finished 2026-12-19T14:59:41Z.

## Result: FAIL

- `draft preparation tests passed (0 failures)` (log line 137).
- `GGUF preparation tests FAILED (1 failures)` (log line 2710). 2560 lines end in `ok`.
- The one failure (log lines 2501 to 2510): `oQh compact images: unable to create Metal pipeline moe_trellis_pass_sm32: error: expression could not be resolved to a constant at device compile time`.
- `make` stopped at `test-engine-metal` (`Error 1`). The targets after it in `check-native-metal`, including `test-sanitizers-metal`, did not run.

## What this does and does not show

- The failing pipeline belongs to the oQh v2 format, which `vendor/splash/docs/models.md` (line 205 onward) describes as an oMLX format for Qwen4-35B-A3B checkpoints. The Phase 0 baseline files are affine 4-bit and 6-bit MLX conversions, a different format.
- Whether the failure affects the baseline models is unverified. No model was loaded.
- Whether the failure comes from the M1 GPU, macOS 27.3 or this Metal toolchain is unverified. No other Mac was tried.
- Because `make` stopped, the kernel tests after the GGUF preparation group and the Metal sanitizer tests have no result here.
