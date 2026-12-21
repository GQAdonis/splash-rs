## ADDED Requirements

### Requirement: Ordered offline media

Accept inline JPEG, PNG, WebP and GIF and inline base64 PDFs only for the reviewed input forms. The service MUST reject remote references and file IDs without fetch. Enforce source byte, page, aspect, scan, pixel and time limits before or during expansion. Preserve orientation, white alpha compositing, resize geometry, model grid, placeholder order, RGB span identity and digest. The worker must fail closed without verified confinement.

#### Scenario: MEDIA-1 Recover distinct visual and textual facts in page order without exposing files or network access

- **GIVEN** Reader of a mixed document using the isolated Phase 2a profile
- **WHEN** a reader submits inline images and a PDF with separate text and visual markers
- **THEN** the service consumes each page as text followed by raster, requests fresh pixels and returns both facts in page order
- **AND** Require all expected page/marker pairs, exact agreed pixel and grid comparisons and one matching reply per requested span. Deny unrelated reads and network. Confirm expiry, reap and no in-process fallback. Reject a cache-only observation.

#### Scenario: Confinement unavailable

- **WHEN** a PDF worker cannot enter its restricted execution environment
- **THEN** the service returns 503 document_unavailable without trying an unrestricted parser

#### Scenario: Exhaustion and cleanup

- **WHEN** a worker attempts an unrelated read or connection, expires, exceeds a bound or receives an oversized document
- **THEN** unrelated access is denied, processing stays within the limits in design.md and the worker is terminated and reaped on breach
- **AND** a failed confinement check blocks PDF service even if the pages look correct

#### Scenario: MEDIA-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Use a new cold cache for each of the image and two-page PDF sets. Before document parsing a separate test-owned process must read a nonsecret scratch sentinel and connect to an isolated loopback listener. Require the actual worker under its production profile to attempt those same operations and independently witness both explicit permission denials. Only fixture resources may be targeted.
- **AND** No attempt, ambiguous error, unreachable baseline or absent evidence blocks the confinement claim. Any permitted worker access is FAIL even with correct pixels. Require real expiry and reap, blocked sandbox launch returning 503 document_unavailable, no network on remote input, rejected overflow and exact page order, text, dimensions, reviewed pixel identities and facts. No in-server retry.

#### Scenario: MEDIA-1 Render full PDF pages with Xberg inside the confined worker

- **WHEN** a reader submits an inline PDF with text and vector shapes
- **THEN** Use Xberg xberg-native-pdf for both page text and whole-page rasterization, including vector shapes, only in the restricted Rust worker.
- **AND** Compare worker identity and resolved dependencies to the approved pins and both page outputs to independent text and RGB references.
- **AND** Require the observed confined Xberg worker for both operations. Missing proof blocks PDF support. Any PDFium or in-process fallback is FAIL.

#### Scenario: MEDIA-1 Refuse file IDs and stop oversized images

- **WHEN** a client submits each file ID and image limit input in fixtures/media/index.json
- **THEN** Require HTTP 400 for file IDs, over-limit source bytes, aspect ratio, source pixels by codec and JPEG scan count. Require zero fetches and engine dispatches, no expansion past the applicable bound, release and subsequent service. Independently witness rejection before raster decoding when JPEG scan count × source pixels exceeds 3,355,443,200. The 51-scan 8192 × 8192 case is within each individual maximum but exceeds the combined limit. A generic decoder error or missing independent witness cannot establish enforcement. Missing safe input blocks the case.

Evidence is required through POST /v1/chat/completions with inline images and a two-page PDF on a fresh isolated cache. PDF and four image formats only. Other document types, OCR and renderer-wide equivalence are excluded. Missing independent references block this claim.
