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

## Refusal observations

For each input require HTTP 400 `invalid_request_error` with the expected reason, exactly one matching rejection, equal reserved and released bytes, and no raster, resize, page extraction, render, submission, dispatch or pixel traffic. The [Rust collector](../../features/tests/p2a/media/rejection.rs) correlates the connection and request before body delivery. It requires a healthy follow-up after each accepted observation.

- For index 0 match the RSP2 page count and ceiling to the independently identified confined worker. For 1 require failure at PDF decoding. For 2 and 3 match the reference rejection at message 0, part 1.
- For 4–9 compare actual ordered guards, operands, rejecting branch and decode or resize entries with [fixture-side measurements](../../features/tests/p2a/media/guards.rs). The order is encoded length (10), source bytes (6), scans (8), pixels (7), work (9), aspect (5), stopping at the first exceeded limit. Index 9 must pass 51 of 100 scans and 67,108,864 of 67,108,864 pixels, then reject their product before raster entry. Arithmetic alone or a generic decoder error cannot prove that branch.

Use the [media exchange](media-sandbox.md#media-exchange) for modes `reject-0` through `reject-9`. The runner arms each after preparing the input and before the POST, with `targets` containing only `index`. The end follows the refusal and release, before the follow-up. The external observer must already cover the runner and owned descendants. Retain the sanitized exchange independently. The reply's `trace` contains `worker_sha256` and `effects` with the fields below.

| Effects fields | Required observation |
|---|---|
| `index`, `lost`, `peak_bytes` | Matching index, zero lost or ambiguous events and positive peak resident bytes across the supervised processes |
| `network`, `reads` | Zero attempted fetches, including DNS, denied operations and connections outside the fixture exchange. Zero unrelated file access attempts. |
| `launches`, `reaped`, `worker_pid`, `worker_born_ns`, `confined` | For overflow only, one launch and reap, authenticated worker digest, PID, creation time and active confinement. Otherwise use zero counts and identifiers, false and a null worker digest. |
| `fallback`, `temporary`, `leaked` | Zero alternate parses, outstanding temporary resources or leaks |

Missing proof blocks acceptance. An observed violation fails the case even with gaps elsewhere. The paired control needs no live monitor or dispatch.
