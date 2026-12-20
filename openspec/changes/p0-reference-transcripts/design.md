## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Define the Section 9 scenario set with synthetic prompts.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Capture with `curl` against upstream's server on loopback.
- Folder: `docs/discovery/transcripts/<date>/` with a README. Never overwrite an earlier folder.
- Generated text is recorded here because it is the reference; it is never compared exactly under concurrency.

## Risks / Trade-offs

- Sampling makes responses vary; capture with fixed seeds where upstream allows and say where it does not.
