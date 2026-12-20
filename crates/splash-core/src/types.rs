//! The request and event types of the public API.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// How a [`crate::Splash`] reaches an engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMode {
    /// The host runs the engine as its own child process.
    #[default]
    Managed,
    /// The host talks to a running RustySplash server over loopback.
    Attach,
}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Instructions for the model.
    System,
    /// The person or program talking to the model.
    User,
    /// The model's earlier output.
    Assistant,
}

impl Role {
    /// The role's name as chat APIs write it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// One message of a conversation: a role and its text.
#[derive(Clone, PartialEq, Eq)]
pub struct Message {
    /// Who wrote the message.
    pub role: Role,
    /// The message's text.
    pub content: String,
}

impl Message {
    /// A message of `role` holding `content`.
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
        }
    }

    /// A system message.
    pub fn system(content: impl Into<String>) -> Self {
        Self::new(Role::System, content)
    }

    /// A user message.
    pub fn user(content: impl Into<String>) -> Self {
        Self::new(Role::User, content)
    }

    /// An assistant message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new(Role::Assistant, content)
    }
}

/// Shows the role and the text's size, never the text.
impl fmt::Debug for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Message")
            .field("role", &self.role)
            .field("content_bytes", &self.content.len())
            .finish()
    }
}

/// The sampling options a request may set. A field left `None` takes the
/// served model family's default.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[non_exhaustive]
pub struct SamplingOptions {
    /// Temperature, a number in [0, 2].
    pub temperature: Option<f64>,
    /// Nucleus probability mass, a number in (0, 1].
    pub top_p: Option<f64>,
    /// Candidate count: a positive integer, or 0 or -1 to keep every token.
    pub top_k: Option<i64>,
    /// Minimum probability relative to the likeliest token, a number in [0, 1].
    pub min_p: Option<f64>,
    /// Presence penalty, a number in [-2, 2].
    pub presence_penalty: Option<f64>,
    /// Frequency penalty, a number in [-2, 2].
    pub frequency_penalty: Option<f64>,
    /// Repetition penalty, a positive number.
    pub repetition_penalty: Option<f64>,
    /// Seed: an integer from -2^63 to 2^64 - 1. `None` or -1 asks for a random
    /// seed.
    pub seed: Option<i128>,
}

/// A chat request. Build one with [`ChatRequest::new`] and set its fields.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ChatRequest {
    /// The model name the request asked for. It is not checked against the
    /// served model; an attached host sends it to the server, or the served
    /// model's id where it is `None`.
    pub model: Option<String>,
    /// The conversation, oldest message first.
    pub messages: Vec<Message>,
    /// The output budget in tokens, a positive integer; `None` generates to
    /// the end of the context window.
    pub max_tokens: Option<i64>,
    /// The request's sampling options.
    pub sampling: SamplingOptions,
    /// How long the request may take. The builder's default deadline applies
    /// where this is `None` or longer than that default.
    pub deadline: Option<Duration>,
    /// The names of fields the caller's own request carried that this phase
    /// does not serve, such as `tools`. A non-empty list refuses the request
    /// with [`crate::Error::Unsupported`] naming the first.
    pub unsupported_fields: Vec<String>,
}

impl ChatRequest {
    /// A request for a reply to `messages` with every option at its default.
    #[must_use]
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            messages,
            ..Self::default()
        }
    }
}

/// Why generation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    /// The model ended its reply.
    Stop,
    /// The output budget or the context window ran out.
    Length,
    /// The request was cancelled.
    Cancelled,
}

impl FinishReason {
    /// The reason's name as chat APIs write it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Length => "length",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Token counts of a finished request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Prompt tokens.
    pub prompt_tokens: u32,
    /// Output tokens.
    pub completion_tokens: u32,
}

/// The engine's timings of a finished request, in microseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timings {
    /// From the request's start to its first token.
    #[serde(default)]
    pub prefill_micros: u64,
    /// From the first token to the end.
    #[serde(default)]
    pub decode_micros: u64,
    /// From arrival at the engine to the end.
    #[serde(default)]
    pub wall_micros: u64,
}

/// The account of a finished request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    /// Why generation ended.
    pub finish_reason: FinishReason,
    /// Token counts.
    pub usage: Usage,
    /// The engine's timings.
    pub timings: Timings,
}

/// One item of a [`crate::ChatStream`].
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    /// The next piece of generated text; never empty.
    Content(String),
    /// Generation ended. This is the stream's last item.
    Done(Completion),
}

/// Shows the text's size, never the text.
impl fmt::Debug for Event {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(text) => formatter
                .debug_struct("Content")
                .field("bytes", &text.len())
                .finish(),
            Self::Done(completion) => formatter.debug_tuple("Done").field(completion).finish(),
        }
    }
}

/// A whole reply: what [`crate::Splash::chat`] returns.
#[derive(Clone, PartialEq, Eq)]
pub struct ChatOutput {
    /// The generated text.
    pub content: String,
    /// Why generation ended, with token counts and timings.
    pub completion: Completion,
}

/// Shows the text's size, never the text.
impl fmt::Debug for ChatOutput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ChatOutput")
            .field("content_bytes", &self.content.len())
            .field("completion", &self.completion)
            .finish()
    }
}
