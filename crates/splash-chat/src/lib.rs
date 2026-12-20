//! Chat template rendering, tokenization and streaming decode.
//!
//! The minimal chat layer of Phase 1: it loads a tokenizer and a chat
//! template from an installed model directory ([`ModelFiles::load`]), turns a
//! text conversation into the token ids and sampling an engine request
//! carries ([`ModelFiles::prepare`]), and turns the token ids the engine
//! streams back into text ([`StreamDecoder`]). It knows nothing about HTTP,
//! the engine process or an async runtime.
//!
//! Nothing here logs, and no error holds message text, completion text or a
//! token id.

mod decode;
mod error;
mod family;
mod json_span;
mod model_files;
mod prepare;
mod prompt_tokenizer;
mod request;
mod sampling;
mod template;

pub use decode::StreamDecoder;
pub use error::{ChatError, UnsupportedField};
pub use family::{NEUTRAL_SAMPLING, QWEN_SAMPLING, SamplingDefaults};
pub use model_files::ModelFiles;
pub use prepare::PreparedPrompt;
pub use request::{ChatRequest, Message, Role, SamplingOptions};
pub use sampling::ResolvedSampling;
