# Engine build, 2026-12-19

Evidence for `p0-engine-build` task 1.2. Raw output only; nothing here is edited.

| File | What it is |
|---|---|
| `make.log` | Full stdout and stderr of the build |
| `make.exit` | Exit status of `make` (0) |
| `make.started`, `make.finished` | UTC start and finish times |

- Command: `make -C /Volumes/T7/Projects/references/splash -j4`
- Run from: `/Volumes/T7/Projects/prometheus/splash-rs`, by Claude Code on Travis's instruction, under method decision `KBD-METHOD-phase-0-discovery-86e3c1d9`.
- `PATH`: the shell's `PATH` with the Claude Code plugin shim directories removed, so `python3` resolved to `/Users/gqadonis/.pyenv/shims/python3` (Python 3.11.3).
- Checkout commit before and after: `4e1b206cf26bef6f6b897a04bb91c05f39651b55`; `git status --porcelain` in the checkout printed nothing after the build.
- Started 2026-12-19T14:47:30Z, finished 2026-12-19T14:50:12Z.
- The log has 55 `metal` compile lines and no `error:` or `warning:` line.

This is a build only. No kernel test, model or server was run. The result and artifact hashes are in `docs/decisions/0001-toolchain.md`.
