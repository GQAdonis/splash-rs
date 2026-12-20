# Phase 0 exit summary

Date: 2026-12-19. Status: **implemented**, closed unmet by owner decision. Nothing here is verified against the Rust service, because none exists yet.

Owner decision (Travis James, 2026-12-19): "run one clean run only, close Phase 0 as unmet and start Phase 1".

## What Phase 0 was for

Phase 1 needs four things before any Rust is written: an engine that builds and runs on the target Mac, the exact server-to-engine protocol, the list of what the Python did, and a baseline to compare against.

## Exit criteria

| Criterion | State | Basis |
|---|---|---|
| Engine vendored and built | met | `vendor/splash` at `4e1b206`; `make` exit 0 (measured); `docs/decisions/0001-toolchain.md` |
| `engine-protocol.md` | met | read from the pinned source; protocol version 20, status schema 8 |
| `python-inventory.md` | met | read from the pinned source |
| `verification.md` | partly met | 5 [V] items answered by reading, 4 unverified (need the running service or Headscale) |
| `inprocess-feasibility.md` (D8) | met | finding: needs-upstream-change |
| D2 confirmed or flipped | confirmed by reading | child process on pipes; not exercised by a Rust client |
| Model files and licences | met | five repositories under `/Volumes/T7/models`; revisions and licences in `verification.md` |
| Baseline recorded | **not met** | load time, one prefill sample and vision parity only; no decode speed, no 32K or 128K, no concurrency |
| Reference transcripts | withdrawn | owner decision: the upstream Python server is never run |
| Section 11 decisions reviewed | open | `docs/decisions/0000-section-11-decisions.md`; items below need the owner |

## Contract scenarios

| Scenario | Verdict | Evidence |
|---|---|---|
| SCN-ENGINE-1, Metal kernel tests | FAIL | `evidence/2026-12-19-check-native-metal/run.log`: one test cannot create pipeline `moe_trellis_pass_sm32`; later groups did not run |
| SCN-MODEL-1, engine runs the baseline model | FAIL | `evidence/2026-12-19-native-reference/test-real-4bit.run3.log`: vision parity PASS, 42 oracle checks PASS, then "production B4 replay: prompt ended right after prefill" |

The full boundary packet was not run as one sequence. Both verdicts come from single runs of each scenario's command during the phase. The two rejection controls were not exercised.

## Carried into Phase 1

- Baseline speed (decode, prefill at 32K and 128K, concurrency, time to first token), measured through the Rust service.
- 6-bit against 4-bit for Decision 2. The 6-bit file loaded in 60.90 s and reported memory shortfalls.
- Protocol open items in `engine-protocol.md` section 16, to be settled by the Rust client talking to the engine.
- The four unverified [V] items.

## For the owner

1. The kernel test failure (`moe_trellis_pass_sm32`) is in the fork's M1 path. Raise with the fork, or accept.
2. The early stop from prefill is unexplained. Phase 1 should make its first scenario a plain chat completion that returns more than one token.
3. Differences from the plan are listed in `verification.md`: lanes are 1 to 8 with default 4, and the image cache is keyed by image, not by the tenant salt (a Phase 4 design question).
4. D8 is needs-upstream-change, and the Rust-only and do-not-modify-vendor rules both bear on it.
5. Open: Headscale access, an independent review route (the judge model collides with the author), and whether downloads may use the Hugging Face token.

## The uncomfortable thing

Phase 0 ends without a passing run of either contract scenario and without a decode speed. Phase 1 starts with evidence that the engine decodes on this Mac, but also with one upstream oracle section failing for a reason nobody has explained. If the Rust service generates empty or one-token replies, the cause could be the engine and not the new code, and this phase did not separate the two.
