## Context

Source of truth: `vendor/splash/runtime/engine/Protocol.hpp` and `Protocol.cpp` at the pin, summarised in `docs/discovery/engine-protocol.md` sections 2 to 7. All integers little-endian; f32 as IEEE bits. No negotiation: a version other than 20 is fatal.

## Goals / Non-Goals

**Goals:** Encode and decode the engine frame protocol.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Pure codec: no I/O, no Tokio, no async. Dependencies are `bytes`, `thiserror` and `serde` (for the status document only).
- Client frames encoded in Phase 1: Request, Cancel, Stop, StatusRequest, ReleaseRequest. GpuShare, MaskResponse and ImagePixels are Phase 2a and are not written now.
- A Phase 1 Request always has constraint None, no image spans, no score tokens and no thinking budget (0xFFFFFFFF). The encoder takes a typed struct that cannot express the others, so an invalid text request cannot be built.
- Every one of the eleven event types is decoded, including MaskRequest and PixelsRequest, so the byte stream never loses sync. Phase 1 never causes those two; the supervisor treats their arrival as a protocol fault.
- An incremental decoder takes arbitrary byte chunks and yields whole frames. It enforces the per-type payload bounds before allocating.
- The status document is kept as raw JSON bytes plus a typed view of only the keys Phase 1 reads (`schema_version`, `ready`, `maximum_context_tokens`, `active_requests`, `weights`, `memory_plan`, `thermal_state`). Unknown keys are preserved. Nested contents are unverified in discovery, so every typed field below the top level is optional.
- Debug output for `StatusView` includes only the schema version, readiness and context limit. `StatusDocument` can report the raw byte count. Neither prints nested engine JSON.
- Errors are a typed enum that mirrors the engine's protocol issue codes. No error carries token ids.
- The golden-frame check lives in the scenario crate and reads the vendored fixture by path at run time.

## Risks / Trade-offs

- The Request layout has only been read. One wrong offset fails every request at the boundary. The golden fixture is the guard: it contains a Request frame.
- The format of the golden file itself (how names and hex are laid out) has to be read before the check is written.
