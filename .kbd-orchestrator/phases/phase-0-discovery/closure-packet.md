# Closure packet — phase-0-discovery

Disposition: **CLOSED_SUPERSEDED**
Bound contract: 7b2194da91e4cb76b1e99647652afc3317e8a42403e38b0cfaf6f15a2ca649cf

## Operator decision
KBD-EXIT-phase-0-discovery-closed-unmet
run one clean run only, close Phase 0 as unmet and start Phase 1

## Exercised
- SCN-ENGINE-1 — FAIL; evidence: docs/discovery/evidence/2026-12-19-check-native-metal/run.log (sha256:09d0a8908eca918fca40c30b6c9cc49f265e61c5bb8c776a36315b85fb49d617)
- SCN-MODEL-1 — FAIL; evidence: docs/discovery/evidence/2026-12-19-native-reference/test-real-4bit.run3.log (sha256:afa4716f177e6d9385bc39766f5f7eb949b46adb1e88fed22096eb9c0186acfa)

## Withdrawn
- scope Four discovery documents and the toolchain record → phase-1-rust-server

## Budget accounting
{"class":"unmetered"}

## Limits
- The boundary packet was not run as one sequence; each verdict is from a single run of the scenario command during the phase.
- The two rejection controls were not exercised.
- No decode speed was measured; the baseline is incomplete.
- No independent review ran (judge model collides with the author).
- The discovery documents and the toolchain record exist but the owner has not reviewed them; that review is carried to the successor.
- Baseline tasks p0-baseline 1.2 to 1.4 were not done and the reference transcripts change was cancelled; baseline speed is to be measured through the Rust service in the successor.

Withdrawn work carries no passing verdict. Release authorization requires its own evidence.
