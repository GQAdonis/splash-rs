# MEDIA-1 inputs and observations

**Planned · NOT_EXERCISED.** A reader needs the facts from the figures on each page in the correct order. Text extraction alone can miss the drawings. Even a correct answer can come from cached pixels. Use the [phase packet and host requirements](phase-2a.md), the [sandbox observation protocol](media-sandbox.md) and the [reviewed media bundle](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/media/index.json) together. This document grants no execution authority.

## Two cold samples

The [journey](../../features/tests/p2a/media.rs) sends the original images and PDF requests once each, in separate fresh installations. It compares the rendered text and expanded prompt against the template and authenticated token vocabulary. The PDF text must precede its corresponding raster. The image canvases come from independent coordinates and colors. The page references are independently rendered PNGs. Compare pixel bytes, digests, dimensions, ordered spans, actual engine pulls and completed pipe writes in memory only. The missing-delivery control removes one PDF reply while retaining the answer observations.

The visible-answer comparison recognizes common English words, synonyms and numerals in order. It can miss a valid paraphrase or accept contradictory wording. It cannot establish arbitrary visual understanding. Preserve the original denominator of two. Never rerun a sample to obtain preferred wording. The sandbox and refusal exercises are outside this denominator.

## Refusals

Run the [ten inputs](../../features/tests/p2a/media/inputs.rs) serially after the sandbox exercises. Each uses its own HTTP exchange. Preserve the service for the follow-up greeting. The admission observer measures reservations, slots and release. The frame and request observers measure submissions, renders, pulls and deliveries. The runner compares the HTTP error, the actual guard and the expected independent measurements before continuing.

| Index | Input | Guard ID | Measurement and ceiling |
|---:|---|---:|---|
| 0 | Overflow PDF | 1 | 65 pages, maximum 64 |
| 1 | Invalid inline PDF base64 | 2 | Exact invalid-document response before worker launch, no numeric limit |
| 2 | Remote URL | 3 | One prohibited URL, none allowed |
| 3 | File ID alongside valid inline data | 4 | One prohibited ID, none allowed |
| 4 | Wide PNG | 5 | Long side 201, maximum 200 times the one-pixel short side |
| 5 | Overlong PNG file | 6 | 33,554,433 bytes, maximum 33,554,432 |
| 6 | Oversized PNG | 7 | 33,562,624 pixels, maximum 33,554,432 |
| 7 | Oversized JPEG | 7 | 67,117,056 pixels, maximum 67,108,864 |
| 8 | Many scans | 8 | 101 scans, maximum 100 |
| 9 | Excess JPEG work | 9 | 51 scans × 8192 × 8192 pixels = 3,422,552,064, maximum 3,355,443,200 |

Bind the host's `/usr/bin/gzip` identity in the runtime manifest. The runner streams the authenticated archive through that process with a 33,554,433-byte output cap and compares the raw SHA-256 before encoding the regular PNG. It independently reads PNG dimensions and JPEG frame and scan headers. Never preview the large images. Before dispatch, the operator must establish fixture review, sufficient resources and external supervision of elapsed time and memory. Retain supervision evidence with the host record. Missing safe inputs or watchdog intervention block the claim.

## Independent host coverage

An authorized monitor must already cover the test runner and descendants before dispatch. A recorder that starts when it sees a window file has missed the request. Use the same private scratch directory specified by the [phase guide](phase-2a.md). Preserve content-free evidence independently and bind the monitor's executable, permissions, event sources, build identities, symbol locations and clock uncertainty to the runtime record.

1. After each rejection and capacity release the runner publishes `media-reject-<index>-window.json` with numeric `pid`, `index`, `start_ns` and `end_ns` in Unix nanoseconds.
2. Within five seconds atomically publish `media-reject-<index>-os.json` as a read-only regular file of at most 4096 bytes. Use only the fields below. The runner records its digest. Never store names, addresses, file contents, image bytes, prompts, answers or token sequences.
3. Stop on unexpected results. Reconcile every external effect and preserve the original recordings. The paired mutation command needs no live monitor or dispatch.

| Fields | Observation |
|---|---|
| `pid`, `index`, `start_ns`, `end_ns` | Match PID and index. Give the actual covering interval. Account for clock uncertainty. |
| `lost`, `peak_bytes` | Number of missing or ambiguous events and positive peak resident bytes across the supervised processes. Report loss if coverage is uncertain. |
| `network`, `reads` | Count all attempted fetches including DNS, denied attempts and connections outside the known test exchange. Count unrelated file access attempts outside the approved worker and runner resources. |
| `launches`, `reaped`, `fallback`, `temporary` | Count document worker launches, corresponding observed reaps, alternate or unconfined parses and outstanding per-request temporary resources. Require one confined worker for overflow only. Correlate process creation, image identity, profile, wait completion, descriptor closes and removals. |
| `rasters`, `scales` | Count entries to actual raster decode and scaling on the candidate. Header reads do not count. Include PDF page rendering. |
| `page_count` | For index 0 supply the unsigned result of the confined worker's Xberg page count at its limit branch. Use null elsewhere. |
| `work_rejected` | For index 9 supply a boolean from the independent guard observation below. Use null when unavailable and for other indices. |

All other fields are unsigned integers. The [rejection collector](../../features/tests/p2a/media/rejection.rs) reads the actual reference-rejection event at message 0, part 1 for indices 2 and 3. For indices 4–9 it compares the preparation worker's guard ID, measured value and maximum against the independently inspected source. The host need not reproduce those internal records.

Use an authorized process observer with the matching debug symbols and validated instruction locations. Observe the overflow worker's page count before the limit return. In [image preparation](../../crates/splash-chat/src/media/raster.rs) trace entry to full raster decoding and resizing separately from header inspection. For index 9 witness the taken rejection branch at the JPEG work comparison, after both individual guards and before raster decoding. Correlate the actual preparation thread and interval. A known bypass means false. Missing instrumentation, ambiguous attribution or an unavailable location means unknown. A generic decoder error or a callback alone cannot establish this branch.

This repository does not supply a trusted OS monitor or prove that the required tracing permissions and observation points are available on the target Mac. Missing evidence is BLOCKED. A successful HTTP refusal cannot establish that the server avoided unsafe operations.
