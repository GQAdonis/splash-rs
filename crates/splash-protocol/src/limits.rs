//! Limits and fixed sizes of protocol version 20.
//!
//! Values are the defaults of `ProtocolLimits` in
//! `vendor/splash/runtime/engine/Protocol.hpp` and the matching constants in
//! `vendor/splash/server/protocol.py`.

/// The only protocol version this codec speaks.
pub const PROTOCOL_VERSION: u16 = 20;
/// The four bytes that open every frame.
pub const FRAME_MAGIC: [u8; 4] = *b"SPLH";
/// Size of the frame header: magic, version, frame type and payload length.
pub const FRAME_HEADER_BYTES: usize = 16;
/// The `schema_version` the engine writes into its status document.
pub const STATUS_SCHEMA_VERSION: u32 = 8;

/// Largest payload of any frame.
pub const MAX_FRAME_PAYLOAD_BYTES: u64 = 256 * 1024 * 1024;
/// Largest status JSON document.
pub const MAX_STATUS_JSON_BYTES: u64 = 32 * 1024 * 1024;
/// Largest error code, error message or start-failure message.
pub const MAX_ERROR_STRING_BYTES: u64 = 1024 * 1024;
/// Most prompt tokens in one request.
pub const MAX_PROMPT_TOKENS: u32 = 1 << 20;
/// Largest value of a request's maximum output tokens.
pub const MAX_OUTPUT_TOKENS: u32 = 1 << 20;
/// Most tokens in one Tokens frame.
pub const MAX_TOKENS_PER_FRAME: u32 = 4096;
/// Most simulation tokens in one MaskRequest frame.
pub const MAX_SIMULATION_TOKENS: u32 = 32;
/// Most mask words in one MaskResponse frame.
pub const MAX_MASK_WORDS: u32 = 1 << 20;
/// Most forced-token words in one MaskResponse frame.
pub const MAX_FORCED_WORDS: u32 = 2 * (MAX_SIMULATION_TOKENS + 1) * MAX_SIMULATION_TOKENS;
/// Most image spans in one request, and most span indices in one PixelsRequest frame.
pub const MAX_IMAGE_SPANS: u32 = 1024;
/// Most patches in one image grid.
pub const MAX_IMAGE_PATCHES: u32 = 16384;
/// Side of one image patch in pixels, as the engine's default limits assume.
pub const IMAGE_PATCH_PIXELS: u32 = 16;
/// Most pixel bytes in one ImagePixels frame: the largest grid, RGB.
pub const MAX_IMAGE_PIXEL_BYTES: u64 =
    MAX_IMAGE_PATCHES as u64 * IMAGE_PATCH_PIXELS as u64 * IMAGE_PATCH_PIXELS as u64 * 3;
/// Fewest option tokens in a score request.
pub const MIN_SCORE_TOKENS: u32 = 2;
/// Most option tokens in a score request, and most option logits in a Done frame.
pub const MAX_SCORE_TOKENS: u32 = 255;
/// Most end tokens in a thinking budget.
pub const MAX_THINKING_END_TOKENS: u32 = 64;
/// Most start tokens in a thinking budget.
pub const MAX_THINKING_START_TOKENS: u32 = 8;
/// The thinking-budget field of a request that has no thinking budget.
pub const NO_THINKING_BUDGET: u32 = u32::MAX;
/// The parent of the first simulation token in a MaskRequest frame.
pub const NO_MASK_PARENT: u32 = u32::MAX;

/// Fixed part of a Request payload.
pub const REQUEST_FIXED_BYTES: u64 = 122;
/// One image span in a Request payload.
pub const IMAGE_SPAN_BYTES: u64 = 40;
/// A Cancel or Stop payload: one request id.
pub const REQUEST_END_BYTES: u64 = 8;
/// Fixed part of a MaskResponse payload.
pub const MASK_RESPONSE_FIXED_BYTES: u64 = 24;
/// A StatusRequest or ReleaseRequest payload: one correlation id.
pub const CORRELATION_BYTES: u64 = 8;
/// A GpuShare payload.
pub const GPU_SHARE_BYTES: u64 = 12;
/// Fixed part of an ImagePixels payload.
pub const IMAGE_PIXELS_FIXED_BYTES: u64 = 12;
/// Fixed part of a Ready payload.
pub const READY_FIXED_BYTES: u64 = 21;
/// A Start payload.
pub const START_BYTES: u64 = 27;
/// A PromptProgress payload.
pub const PROMPT_PROGRESS_BYTES: u64 = 20;
/// Fixed part of a Tokens payload.
pub const TOKENS_FIXED_BYTES: u64 = 16;
/// Fixed part of a MaskRequest payload.
pub const MASK_REQUEST_FIXED_BYTES: u64 = 24;
/// Fixed part of a PixelsRequest payload.
pub const PIXELS_REQUEST_FIXED_BYTES: u64 = 12;
/// Fixed part of a Done payload.
pub const DONE_FIXED_BYTES: u64 = 62;
/// Fixed part of an Error payload.
pub const ERROR_FIXED_BYTES: u64 = 27;
/// Fixed part of a StatusJson payload.
pub const STATUS_JSON_FIXED_BYTES: u64 = 8;
/// Fixed part of a StartFailed payload.
pub const START_FAILED_FIXED_BYTES: u64 = 26;
/// A Warming payload.
pub const WARMING_BYTES: u64 = 8;

/// Largest Tokens payload: the fixed part and a full batch.
pub const MAX_TOKENS_PAYLOAD_BYTES: u64 = TOKENS_FIXED_BYTES + MAX_TOKENS_PER_FRAME as u64 * 4;
