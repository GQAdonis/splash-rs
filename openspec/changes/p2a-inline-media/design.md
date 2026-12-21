# Read inline images and PDF pages safely

## Context

A reader needs the visual facts in a figure as well as the text on the same page. Cached input or text-only extraction can hide a missing image path.

## Goals and non-goals

Recover distinct visual and textual facts in page order without exposing files or network access. Limit claims to owner-reviewed cases on the approved machine. No Python, public listener, engine modification, or speed claim.

## Decisions

Use cand-003 for the four source codecs with pre-decode bounds. Bind the model processor and grid explicitly. Preserve ordered text and pixels through both public modes. Restrict PDF processing to a disposable Rust worker, a reviewed profile, empty environment, necessary resources and inherited descriptors. Reap on every exit. The engine only receives bytes for requested spans. Use the owner-selected Xberg crate xberg-native-pdf for page text and whole-page rasterization. Version 1.5.5 remains a candidate pending pin and dependency review. This selection supersedes cand-004. Verify dependency closure and fidelity before claiming equivalence. Do not load PDFium, enable OCR or broaden the format set.

For Qwen cap each image at 32 MiB, aspect 200, source pixels 32 × 1024² (JPEG 64 × 1024² with at most 100 scans) and prepared pixels 65,536–4,194,304. Independently witness rejection before raster decoding when JPEG scan count × source pixels exceeds 3,355,443,200. The 51-scan 8192 × 8192 case is within each individual maximum but exceeds the combined limit. Apply orientation, white alpha, bicubic resize and 32-aligned dimensions. Bind patch 16 and merge 2 to the approved processor. Preserve digest inputs and answer one frame per missing index only.

For PDF enforce 64 MiB and 64 pages across documents, finite positive dimensions, aspect at most 200, 1,048,576 pixels per page, one million text characters and 32 MiB rendered data as in the source. Follow the source scale ceiling of 2 and account for rounding. Each page contributes text then raster. Disallow URLs and file IDs. Require a deny-by-default host profile, no network or unrelated file access, 30 s maximum clipped by the request deadline, 1 GiB supervised memory and 64 MiB worker output. Worker or sandbox startup failure returns 503 document_unavailable. Never retry without confinement.

## Risks and trade-offs

The recalled pixel gap persists even if a warm request succeeds. A one-byte resize difference changes the digest. Worker startup or sandbox failure must never trigger in-server parsing. No renderer approval follows from specification.

## Evidence and rollout

Source basis — server/images.py:33–58,194–294, documents.py:17–27,109–162,293–315, document_worker.py:27–45,148–321 and runtime/engine/Protocol.hpp:147–180,379–388 and the [Xberg source assessment](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/research/xberg.md). Paths beginning with server/ or runtime/ refer to pinned Splash. The [prior lessons](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/prior-context.md) are historical. The [analysis](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/analysis.md) and [decision log](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/decision-log.md) explain the bounded choices. Preserve existing text behavior. If the agreed cases fail, stop at the boundary and retain evidence for an authorized repair. No automatic rollback of the user's files.

See [verification](verification.md) and the [phase register](../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/specification.md) for assumptions, dependencies, approval and the exact gate.
