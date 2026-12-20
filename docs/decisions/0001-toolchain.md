# 0001. Toolchain record

| | |
|---|---|
| **Date** | 2026-12-19 |
| **Status** | Implemented. The engine built on this Mac on 2026-12-19 (exit 0). Upstream's Metal kernel tests were run once the same day and failed on one test. |
| **Authorship** | Drafted by Claude (AI-assisted) from commands run on the target Mac and from the pinned engine source. Review by Travis James is pending. |
| **Requirement** | OpenSpec change `p0-engine-build`, capability `engine-toolchain`, requirement "Toolchain record". |

Each fact below is marked **measured** (printed by a command on this Mac on 2026-12-19), **read** (from the source at the pinned commit) or **unverified**.

## Machine

| Item | Value | Mark | Command |
|---|---|---|---|
| Model | Apple M1 Max, arm64 | measured | `sysctl -n machdep.cpu.brand_string`, `uname -m` |
| Memory | 64 GB (68719476736 bytes) | measured | `sysctl -n hw.memsize` |
| GPU | 32 cores, Metal 4 | measured | `system_profiler SPDisplaysDataType` |
| macOS | 27.3, build 26C62 | measured | `sw_vers` |

The plan, the `p0-engine-build` design and the adopted phase contract say macOS 26.7.4. `sw_vers` reports 27.3. This record follows the command output. The other documents are not corrected here.

## Tools

| Tool | Version | Mark | Command |
|---|---|---|---|
| Xcode | 27.2, build 27B48, at `/Applications/Xcode.app/Contents/Developer` | measured | `xcodebuild -version`, `xcode-select -p` |
| macOS SDK | 27.2 | measured | `xcrun -sdk macosx --show-sdk-version` |
| Metal Toolchain | 32023.922.4 (`metalfe-32023.922.4`), build 27B47, status installed, identifier `com.apple.dt.toolchain.Metal.32023.922.4` | measured | `xcrun metal --version`, `xcodebuild -showComponent MetalToolchain` |
| C++ compiler | Apple clang 21.0.0 (`clang-2100.3.34.1`), target `arm64-apple-darwin27.3.0` | measured | `xcrun -sdk macosx clang++ --version` |
| make | GNU Make 3.81 at `/usr/bin/make` | measured | `make --version` |
| cargo | 1.100.1 (3acc79c0c 2026-11-05) | measured | `cargo --version` |
| rustc | 1.100.1 (20ddd0171 2026-11-25) | measured | `rustc --version` |
| Python for the build | 3.11.3, `/Users/gqadonis/.pyenv/shims/python3` | measured | `which python3`, `python3 --version` with the plugin shims off `PATH` |

The engine build does not use cargo or rustc. They are recorded because the OpenSpec requirement names cargo and later phases use it.

A Homebrew clang 23.1.1 is first on `PATH` in this shell. The Makefile calls the compiler as `xcrun -sdk macosx clang++` (line 2), so the Apple compiler above is the one the build uses (read).

Upstream's stated needs (read, `vendor/splash/docs/README.md` lines 23 to 27): Apple Silicon, macOS 26.4 or later, Xcode 26 or newer, Python 3.12 to 3.14 and a Metal 4 compiler with `uint4b_format` tensor support. The Makefile sets the deployment target to macOS 26.4 (line 62) and compiles the kernels with `-std=metal4.0` (line 64). Metal Toolchain 32023.922.4 compiled all 55 kernel sources of the pinned commit without an error or warning (measured, see "Build result").

## Engine source

| Item | Value | Mark |
|---|---|---|
| Vendored engine | `vendor/splash`, git submodule of `https://github.com/GQAdonis/splash.git` | measured (`git submodule status`, `git -C vendor/splash remote -v`) |
| Pinned commit | `4e1b206cf26bef6f6b897a04bb91c05f39651b55` | measured (`git -C vendor/splash rev-parse HEAD`) |
| Build checkout | `/Volumes/T7/Projects/references/splash`, branch `m1-1.8.2`, `1.8.2-m1-16-g4e1b206c` | measured (`git -C ... branch --show-current`, `describe --tags`) |
| Build checkout commit | `4e1b206cf26bef6f6b897a04bb91c05f39651b55`, the same as the pin | measured (`git -C ... rev-parse HEAD`) |
| Build checkout state | No uncommitted changes before and after the build (`build/` is ignored by git) | measured (`git -C ... status --porcelain`) |
| `vendor/splash` state | No uncommitted changes | measured (`git -C vendor/splash status --porcelain`) |

The engine is built in the references checkout, not in `vendor/splash`, because upstream's Makefile writes `build/` and `.venv/` into its own tree and `vendor/splash` must stay unchanged.

## Build commands, in order

Run from any directory. All four steps were run on 2026-12-19. Step 3 failed; see "Kernel test result".

1. Confirm the checkout is at the pin:

   ```sh
   git -C /Volumes/T7/Projects/references/splash rev-parse HEAD
   ```

   Expected output: `4e1b206cf26bef6f6b897a04bb91c05f39651b55`.

2. Build the engine:

   ```sh
   make -C /Volumes/T7/Projects/references/splash
   ```

   The default target is `all`, which builds `build/splash` (Makefile lines 42 and 80). The build on 2026-12-19 added `-j4`, as upstream's server guide does (`docs/server.md` line 8); the phase contract uses plain `make`.

3. Run the Metal kernel tests (contract scenario SCN-ENGINE-1):

   ```sh
   make -C /Volumes/T7/Projects/references/splash check-native-metal
   ```

   Per `docs/validate.md`, this runs the kernel tests under shader validation, the Linear pipeline resource check without it, then `test-sanitizers-metal`.

4. Confirm the vendored engine is unchanged:

   ```sh
   git -C /Volumes/T7/Projects/prometheus/splash-rs status --porcelain vendor/splash
   ```

   Expected output: nothing.

When a model is needed, upstream's form is `make install MODEL=<repo>`, which also creates `.venv/` for upstream's own server. That step belongs to `p0-model-files` and needs Travis's approval of the download.

## Build result (measured, 2026-12-19)

`make -C /Volumes/T7/Projects/references/splash -j4` exited 0. It ran from 14:47:30 to 14:50:12 UTC (2 minutes 42 seconds). The log has 55 `metal` compile lines and no `error:` or `warning:` line. Raw output: `docs/discovery/evidence/2026-12-19-engine-build/`.

The build identity file reads `build_id` `src-482f2330668533968618fa057db8d6989240a312043d8248698ec2f24f634928`.

This shows the engine compiles and links here. It does not show the kernels compute correct results on the M1 GPU; that is what step 3 checks.

| Output | Path in the build checkout | Bytes | SHA-256 |
|---|---|---|---|
| Engine binary (Mach-O arm64) | `build/splash` | 6382728 | `e9e9d0e2f523e91720628672e1082fc5219753ba55b125a0033359939892bc07` |
| Engine static library | `build/engine/libsplash.a` | 11263888 | `c9a53b15826ea7100955d6057d81bd115d0b5eb3173a186221b4591b7ae13aae` |
| Kernel library | `build/splash.metallib` | 210334491 | `0fad90fc102c7fd799cd3623db4d5513f4386926233f8e2570c7e409003d1e69` |
| Host-step kernel library | `build/host-step.metallib` | 4648 | `9f94af73a1a7ab440d381268281989cb80698b3921ebec95772e2b889fc54ffb` |
| Build identity | `build/engine/build-identity.json` | 186 | `3a362d7975c7448dbea19aa4a62da2fae72f1b572fb04f91fd116a58513314b8` |

Whether a rebuild reproduces these hashes byte for byte is unverified.

## Kernel test result (measured, 2026-12-19)

`make -C /Volumes/T7/Projects/references/splash check-native-metal` exited 2 after 6 minutes 34 seconds. Raw output: `docs/discovery/evidence/2026-12-19-check-native-metal/`.

- The draft preparation tests passed (0 failures).
- The GGUF preparation tests failed with 1 failure; 2560 log lines end in `ok`.
- The failure: `oQh compact images: unable to create Metal pipeline moe_trellis_pass_sm32: error: expression could not be resolved to a constant at device compile time`.
- `make` stopped at `test-engine-metal`, so the later targets, including `test-sanitizers-metal`, did not run.

The failing pipeline belongs to the oQh v2 format for Qwen4-35B-A3B checkpoints (`vendor/splash/docs/models.md` line 205 onward, read). The Phase 0 baseline files are affine MLX conversions, a different format. Whether the failure affects them is unverified, and so is its cause (M1 GPU, macOS 27.3 or the Metal toolchain).

As the phase contract is written, scenario SCN-ENGINE-1 requires every Metal kernel test to pass. A boundary run with this result would be a FAIL.

## Vendored engine after the build (measured)

- `git status --porcelain vendor/splash` in the project printed nothing.
- `git -C vendor/splash status --porcelain` printed nothing.
- `git -C vendor/splash rev-parse HEAD` printed `4e1b206cf26bef6f6b897a04bb91c05f39651b55`.

The build wrote only to `build/` in the references checkout. It did not create `.venv/`.

## Python

The build needed Python. A plain `make` needs a `python3` on `PATH` (read, and measured: every compile line in the build log starts with `python3 dev/tools/build_config.py record`):

- `BUILD_ID_PYTHON ?= python3` (Makefile line 19).
- Every compile, archive and link step runs through `$(BUILD_ID_PYTHON) dev/tools/build_config.py record` (lines 231 and 232, used in the rules from line 404).
- The build identity is written by `$(BUILD_ID_PYTHON) dev/tools/build_identity.py write` (line 398).

This is upstream's build tooling in upstream's tree. It is not project code, and the "no Python" rule for new code is not affected. It does mean RustySplash cannot build the engine from source without Python unless upstream changes; that is a fact for the Phase 7 packaging work, not a Phase 0 action.

Interpreters on this Mac:

| Interpreter | Version | Mark |
|---|---|---|
| `/Users/gqadonis/.pyenv/shims/python3` | 3.11.3; the one the build used | measured |
| `/usr/bin/python3` | 3.9.6 | measured |
| `/opt/homebrew/bin/python3` | 3.14.7 | measured |
| `/opt/homebrew/bin/python3.13` | 3.13.15 | measured |
| `python3` in the agent's shell | A shim from a Claude Code plugin that refuses to run and prints "Use `uv run python`" | measured |

The shim is first on `PATH` only in the agent's shell. The build was run with the plugin shim directories removed from `PATH`, so `python3` resolved to pyenv's 3.11.3. The two build scripts ran on 3.11.3, which is below the 3.12 to 3.14 that upstream states for building from source. Upstream's server needs its own environment (`make install` looks for `python3.13`, `python3`, `python3.12`, `python3.14`, Makefile line 18, and requires 3.12 to 3.14, line 128); that is not exercised here.

## Open items

- One Metal kernel test fails on this Mac (oQh `moe_trellis_pass_sm32` pipeline), and the tests after it did not run. Its cause and its effect on the baseline models are unverified.
- The contract's `build-engine` command is a plain `make`. From the agent's shell it works only with the plugin shims off `PATH`.
- The macOS version in the plan, the design and the adopted contract (26.7.4) disagrees with this Mac (27.3).
