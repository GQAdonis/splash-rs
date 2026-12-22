//! Chat template rendering, tokenization and streaming decode.
//!
//! A [`Conversation`] keeps declarations, replay bindings and reasoning
//! separate from text. The chat layer loads a tokenizer and a chat
//! template from an installed model directory ([`ModelFiles::load`]), turns a
//! text conversation into the token ids and sampling an engine request
//! carries ([`ModelFiles::prepare`]), and turns the token ids the engine
//! streams back into text ([`StreamDecoder`]). It knows nothing about HTTP,
//! the engine process or an async runtime.
//!
//! Nothing here logs, and no error holds message text, completion text or a
//! token id.

mod argument;
mod call_parser;
mod conversation;
mod decode;
pub mod document;
mod error;
mod family;
mod grammar;
mod json_span;
mod matcher;
mod media;
mod model_files;
mod output;
pub mod pattern;
mod prepare;
mod projection;
mod prompt_tokenizer;
mod render;
mod request;
mod sampling;
mod schema;
mod stop;
mod template;
mod template_json;
mod thinking;
mod tools;
pub mod validation;

pub use conversation::{ChatMessage, ContentPart, Conversation, ValidatedConversation};
pub use decode::StreamDecoder;
pub use error::ChatError;
pub use family::{NEUTRAL_SAMPLING, QWEN_SAMPLING, SamplingDefaults};
pub use matcher::{ConstraintFactory, ConstraintMatcher, ConstraintTail, MaskInput, MaskRows};
pub use media::{DocumentPage, ImageLimit, MediaEvent, MediaOptions, PreparedImage};
pub use model_files::ModelFiles;
pub use output::{Output, OutputCollector, OutputDelta, OutputFinish, ToolCall};
pub use prepare::{PreparedConversation, PreparedPrompt};
pub use projection::{GenerationEnd, OutputMode, OutputProjector, ProjectionEnd};
pub use request::{ChatRequest, Message, Role, SamplingOptions};
pub use sampling::ResolvedSampling;
pub use schema::{ConstraintPlan, ResponseFormat};
pub use thinking::{ReasoningEffort, ThinkingOptions};
pub use tools::{CallArguments, HistoryCall, Tool, ToolChoice, ToolPolicy};
