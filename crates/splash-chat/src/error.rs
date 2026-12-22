//! The chat layer's errors.
//!
//! No variant carries message text, completion text or token ids: only field
//! names, file paths, sizes, counts and the template engine's own error class.

use std::path::PathBuf;

/// Why the chat layer could not load a model's files, prepare a request or
/// decode output.
#[derive(Debug, thiserror::Error)]
pub enum ChatError {
    /// A file of the model directory could not be read as UTF-8 text.
    #[error("cannot read {}: {source}", .path.display())]
    ModelFile {
        /// The file that could not be read.
        path: PathBuf,
        /// The operating system's error.
        #[source]
        source: std::io::Error,
    },
    /// A JSON file of the model directory does not have the expected shape.
    #[error("{file} is not valid: {reason}")]
    ModelJson {
        /// The file's name inside the model directory.
        file: &'static str,
        /// The parser's description of the fault.
        reason: String,
    },
    /// The tokenizer library refused `tokenizer.json`.
    #[error("tokenizer.json could not be loaded: {reason}")]
    TokenizerLoad {
        /// The tokenizer library's description of the fault.
        reason: String,
    },
    /// The tokenizer cannot keep its added tokens out of the text a client sends.
    #[error("tokenizer cannot be served: {reason}")]
    TokenizerContract {
        /// The rule the tokenizer breaks.
        reason: &'static str,
    },
    /// The chat template does not compile.
    #[error("chat template does not compile: {kind} at template line {line}")]
    TemplateSyntax {
        /// The template engine's error class.
        kind: String,
        /// The template line, zero when unknown.
        line: usize,
    },
    /// The chat template failed while rendering a conversation.
    #[error("messages could not be rendered: {kind} at template line {line}")]
    TemplateRender {
        /// The template engine's error class.
        kind: String,
        /// The template line, zero when unknown.
        line: usize,
    },
    /// The chat template does not behave as request preparation needs.
    #[error("chat template cannot be served: {reason}")]
    TemplateContract {
        /// The rule the template breaks.
        reason: &'static str,
    },
    /// The request's messages cannot form a conversation.
    #[error("{reason}")]
    InvalidMessages {
        /// The rule the messages break, as upstream words it.
        reason: &'static str,
    },
    /// An image header exceeded the source pixel budget for its codec.
    #[error("source image exceeds the pixel limit: {pixels} pixels > {limit} for a {codec} image{suffix}")]
    SourcePixels {
        /// Width times height from the source header.
        pixels: u64,
        /// Maximum allowed for this format.
        limit: u64,
        /// Name of the detected format.
        codec: &'static str,
        /// Additional JPEG limit for non-JPEG sources.
        suffix: &'static str,
    },
    /// An inline PDF reached preparation without the confined worker.
    #[error("document worker unavailable")]
    DocumentUnavailable,
    /// The caller stopped image preparation or reached its deadline.
    #[error("media preparation cancelled")]
    MediaCancelled,
    /// A request field holds a value outside what the engine accepts.
    #[error("{field} must be {requirement}")]
    InvalidField {
        /// The field's name.
        field: &'static str,
        /// The values the field may take.
        requirement: &'static str,
    },
    /// The prompt leaves no room for output in the context window.
    #[error("the prompt is {prompt_tokens} tokens; at most {limit} fit the context window")]
    ContextLength {
        /// The prompt's token count.
        prompt_tokens: u32,
        /// The largest prompt the context window takes.
        limit: u32,
    },
    /// The tokenizer failed to encode a prompt.
    #[error("the prompt could not be tokenized")]
    Tokenize,
    /// The tokenizer failed to decode output tokens.
    #[error("output tokens could not be decoded")]
    Decode,
    /// A later decode changed text an earlier step had already returned.
    #[error("incremental tokenizer output diverged")]
    DecodeDiverged,
    /// A purported call or fragment sequence did not form a usable response.
    #[error("invalid model output: {reason}")]
    InvalidOutput {
        /// A static description, never a model-generated value.
        reason: &'static str,
    },
    /// A natural answer failed JSON validation or exhausted its pattern budget.
    #[error("output validation failed")]
    OutputValidationFailed,
    /// A running grammar could not account for the generated tokens or masks.
    #[error("output constraint failed")]
    ConstraintFailed,
    /// The tokenizer holds token ids the engine's vocabulary does not.
    #[error(
        "tokenizer vocabulary ({tokenizer} tokens) does not fit the engine's ({engine} tokens)"
    )]
    VocabularyMismatch {
        /// The tokenizer's vocabulary size: its highest token id plus one.
        tokenizer: u32,
        /// The vocabulary size the engine's Ready states.
        engine: u32,
    },
    /// The engine stops at tokens the tokenizer does not know.
    #[error("{unknown} of the engine's {total} stop tokens are not in the tokenizer")]
    UnknownStopTokens {
        /// How many stop tokens the tokenizer lacks.
        unknown: usize,
        /// How many stop tokens the engine named.
        total: usize,
    },
}
