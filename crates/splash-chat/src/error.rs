//! The chat layer's errors.
//!
//! No variant carries message text, completion text or token ids: only field
//! names, file paths, sizes, counts and the template engine's own error class.

use std::fmt;
use std::path::PathBuf;

/// A request field Phase 1 does not serve. A request that uses one is refused,
/// never served as though the field were absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnsupportedField {
    /// The top-level `tools` array.
    Tools,
    /// The top-level `tool_choice`.
    ToolChoice,
    /// An assistant message's `tool_calls`.
    ToolCalls,
    /// A message whose role is `tool`.
    ToolRole,
    /// Message content that is not text: an image, a file or another part type.
    NonTextContent,
    /// The top-level `response_format`.
    ResponseFormat,
    /// The top-level `reasoning_effort`.
    ReasoningEffort,
    /// `enable_thinking`, top-level or inside `chat_template_kwargs`.
    EnableThinking,
    /// The top-level `thinking_token_budget`.
    ThinkingTokenBudget,
    /// The top-level `preserve_thinking`.
    PreserveThinking,
    /// An assistant message's `reasoning_content` or `reasoning`.
    ReasoningContent,
    /// The top-level `chat_template_kwargs`.
    ChatTemplateKwargs,
    /// The top-level `stop` sequences.
    Stop,
    /// A non-empty top-level `logit_bias`.
    LogitBias,
    /// The top-level `ignore_eos`.
    IgnoreEos,
}

impl UnsupportedField {
    /// The field's name as an API client wrote it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tools => "tools",
            Self::ToolChoice => "tool_choice",
            Self::ToolCalls => "tool_calls",
            Self::ToolRole => "role: tool",
            Self::NonTextContent => "content",
            Self::ResponseFormat => "response_format",
            Self::ReasoningEffort => "reasoning_effort",
            Self::EnableThinking => "enable_thinking",
            Self::ThinkingTokenBudget => "thinking_token_budget",
            Self::PreserveThinking => "preserve_thinking",
            Self::ReasoningContent => "reasoning_content",
            Self::ChatTemplateKwargs => "chat_template_kwargs",
            Self::Stop => "stop",
            Self::LogitBias => "logit_bias",
            Self::IgnoreEos => "ignore_eos",
        }
    }
}

impl fmt::Display for UnsupportedField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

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
    /// The request uses a field Phase 1 does not serve.
    #[error("{field} is not supported")]
    Unsupported {
        /// The refused field.
        field: UnsupportedField,
    },
    /// The request's messages cannot form a conversation.
    #[error("{reason}")]
    InvalidMessages {
        /// The rule the messages break, as upstream words it.
        reason: &'static str,
    },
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
