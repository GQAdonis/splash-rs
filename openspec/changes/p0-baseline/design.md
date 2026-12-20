## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Write the baseline procedure, then run it with upstream's own benchmarks and server.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Use upstream's tools from `docs/validate.md`: `make test-performance-real MODEL=...`, `make benchmark-backend MODEL=...` for 2K to 128K contexts, `dev/benchmarks/speed.py` against a running server, and `dev/benchmarks/serving` for concurrency. Exact flags for 1, 2, 4 and 8 clients are not read yet.
- Numbers go in the document; raw outputs go in a dated folder under `docs/discovery/evidence/` with a README.
- No generated text is recorded; only sizes, timings and counts.

## Risks / Trade-offs

- Runs tie up the GPU for hours and need the Mac left alone; desktop use changes the numbers and can trigger aborts.
- The reported M1 figures may not reproduce.
