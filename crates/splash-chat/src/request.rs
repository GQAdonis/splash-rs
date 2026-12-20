//! The chat request as the chat layer reads it: plain fields, no HTTP and no
//! JSON. The API crate builds one from a request body.

use std::fmt;

use crate::error::UnsupportedField;

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Instructions for the model. The API's `developer` role is this role.
    System,
    /// The person or program talking to the model.
    User,
    /// The model's earlier output.
    Assistant,
}

impl Role {
    /// The role's name as the chat template reads it.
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
    /// The message's text. Several text parts are joined by the caller.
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
/// served family's default, or the value that leaves the logits unchanged.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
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
    /// seed; another negative value is taken as its 64 bits.
    pub seed: Option<i128>,
}

/// A chat request. Whether it streams is the API crate's concern.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChatRequest {
    /// The model name the request asked for. The chat layer does not check it
    /// against the served model: aliases belong to the API crate.
    pub model: String,
    /// The conversation, oldest message first.
    pub messages: Vec<Message>,
    /// The output budget the request names (`max_completion_tokens` or
    /// `max_tokens`); `None` generates to the end of the context window.
    pub max_tokens: Option<i64>,
    /// The request's sampling options.
    pub sampling: SamplingOptions,
    /// Every field the request carried that Phase 1 does not serve, in the
    /// order the caller found them. A non-empty list refuses the request.
    pub unsupported: Vec<UnsupportedField>,
}
