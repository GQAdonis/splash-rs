//! The request and event types of the public API.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use splash_chat::{
    ChatMessage, ContentPart, Conversation, OutputDelta, ResponseFormat, SamplingOptions,
    ThinkingOptions, Tool, ToolCall, ToolChoice,
};

use crate::observation::Hooks;

/// How a [`crate::Splash`] reaches an engine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum EngineMode {
    /// The host runs the engine as its own child process.
    #[default]
    Managed,
    /// The host talks to a running RustySplash server over loopback.
    Attach,
}

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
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

impl From<Message> for ChatMessage {
    fn from(message: Message) -> Self {
        let content = message.content;
        match message.role {
            Role::System => Self::System { content, tools: Vec::new() },
            Role::User => Self::User(vec![ContentPart::Text(content)]),
            Role::Assistant => Self::Assistant {
                content,
                reasoning_content: None,
                tool_calls: Vec::new(),
            },
        }
    }
}

/// A chat request. Build one with [`ChatRequest::new`] and set its fields.
#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ChatRequest {
    /// The model name the request asked for. It is not checked against the
    /// served model; an attached host sends it to the server, or the served
    /// model's id where it is `None`.
    pub model: Option<String>,
    /// Text-only conversation, oldest message first. Leave empty for `history`.
    pub messages: Vec<Message>,
    /// Ordered rich history, including text, media, prior calls and results.
    /// Supply this or `messages`. Supplying both is an error.
    pub history: Vec<ChatMessage>,
    /// Functions available for this turn.
    pub tools: Vec<Tool>,
    /// Which calls to permit or require.
    pub tool_choice: ToolChoice,
    /// Whether a turn may return more than one invocation.
    pub parallel_tool_calls: Option<bool>,
    /// Format required of a naturally completed non-tool answer.
    pub response_format: ResponseFormat,
    /// Reasoning controls, including prior-turn preservation.
    pub thinking: ThinkingOptions,
    /// Sequences to suppress and stop at, even across token boundaries.
    pub stop: Vec<String>,
    /// Continue past model stop tokens.
    pub ignore_eos: bool,
    /// Output budget that takes precedence over `max_tokens`.
    pub max_completion_tokens: Option<i64>,
    /// The output budget in tokens, a positive integer; `None` generates to
    /// the end of the context window.
    pub max_tokens: Option<i64>,
    /// The request's sampling options.
    pub sampling: SamplingOptions,
    /// How long the request may take. The builder's default deadline applies
    /// where this is `None` or longer than that default.
    pub deadline: Option<Duration>,
    pub(crate) hooks: Hooks,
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

    /// Extract generation input after model selection and deadline setup.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error::InvalidRequest`] for two competing histories.
    pub fn into_conversation(mut self) -> Result<Conversation, crate::Error> {
        let messages = if self.messages.is_empty() {
            self.history
        } else if self.history.is_empty() {
            // The original text API always rendered a closed reasoning
            // prefix. Rich histories keep the model's own default.
            if self.thinking == ThinkingOptions::default() {
                self.thinking.enable_thinking = Some(false);
            }
            self.messages.into_iter().map(ChatMessage::from).collect()
        } else {
            return Err(crate::Error::InvalidRequest {
                field: "messages".to_owned(),
                message: "supply either text messages or rich history".to_owned(),
            });
        };
        Ok(Conversation {
            messages,
            tools: self.tools,
            tool_choice: self.tool_choice,
            parallel_tool_calls: self.parallel_tool_calls,
            response_format: self.response_format,
            thinking: self.thinking,
            sampling: self.sampling,
            max_completion_tokens: self.max_completion_tokens,
            max_tokens: self.max_tokens,
            stop: self.stop,
            ignore_eos: self.ignore_eos,
        })
    }
}

impl From<Conversation> for ChatRequest {
    fn from(conversation: Conversation) -> Self {
        Self {
            history: conversation.messages,
            tools: conversation.tools,
            tool_choice: conversation.tool_choice,
            parallel_tool_calls: conversation.parallel_tool_calls,
            response_format: conversation.response_format,
            thinking: conversation.thinking,
            sampling: conversation.sampling,
            max_completion_tokens: conversation.max_completion_tokens,
            max_tokens: conversation.max_tokens,
            stop: conversation.stop,
            ignore_eos: conversation.ignore_eos,
            ..Self::default()
        }
    }
}

/// Why generation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum FinishReason {
    /// The model ended its reply.
    Stop,
    /// The reply contains complete tool invocations for the caller.
    ToolCalls,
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
            Self::ToolCalls => "tool_calls",
            Self::Length => "length",
            Self::Cancelled => "cancelled",
        }
    }
}

/// Breakdown of prompt tokens already included in the input count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PromptTokenDetails {
    /// Matched prefix reported at the start of this request.
    pub cached_tokens: u32,
}

/// Breakdown of output tokens already included in the completion count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CompletionTokenDetails {
    /// Output tokens spent on reasoning.
    pub reasoning_tokens: u32,
}

/// Token counts of a finished request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usage {
    /// Prompt tokens.
    pub prompt_tokens: u32,
    /// Output tokens.
    pub completion_tokens: u32,
    /// Breakdown of prompt tokens.
    #[serde(default)]
    pub prompt_tokens_details: PromptTokenDetails,
    /// Breakdown of completion tokens.
    #[serde(default)]
    pub completion_tokens_details: CompletionTokenDetails,
}

impl Usage {
    /// Total tokens without double-counting cached tokens or reasoning.
    #[must_use]
    pub fn total_tokens(self) -> u64 {
        u64::from(self.prompt_tokens) + u64::from(self.completion_tokens)
    }
}

/// The engine's timings of a finished request, in microseconds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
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
    /// Tokens emitted together at the first native emission, before the
    /// decode interval. Absent when the transport obscures that boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_token_batch_tokens: Option<u32>,
    /// Draft tokens proposed, absent for inactive drafting.
    #[serde(default, rename = "draft_n", skip_serializing_if = "Option::is_none")]
    pub drafted_tokens: Option<u32>,
    /// Draft tokens retained, present even for zero acceptances when active.
    #[serde(default, rename = "draft_n_accepted", skip_serializing_if = "Option::is_none")]
    pub accepted_draft_tokens: Option<u32>,
}

/// The account of a finished request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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
    /// Reasoning, separate from visible text and call arguments.
    Reasoning(String),
    /// Start a call at its zero-based turn index with a stable replay ID.
    ToolStart { index: usize, id: String, name: String },
    /// Append this JSON fragment to the indicated call only.
    ToolArguments { index: usize, fragment: String },
    /// Generation ended. This is the stream's last item.
    Done(Completion),
}

impl From<OutputDelta> for Event {
    fn from(delta: OutputDelta) -> Self {
        match delta {
            OutputDelta::Content(text) => Self::Content(text),
            OutputDelta::Reasoning(text) => Self::Reasoning(text),
            OutputDelta::ToolStart { index, id, name } => Self::ToolStart { index, id, name },
            OutputDelta::ToolArguments { index, fragment } => {
                Self::ToolArguments { index, fragment }
            }
        }
    }
}

/// Shows the text's size, never the text.
impl fmt::Debug for Event {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(text) => formatter
                .debug_struct("Content")
                .field("bytes", &text.len())
                .finish(),
            Self::Reasoning(text) => formatter
                .debug_tuple("ReasoningBytes")
                .field(&text.len())
                .finish(),
            Self::ToolStart { index, .. } => formatter.debug_tuple("ToolStart").field(index).finish(),
            Self::ToolArguments { index, fragment } => formatter
                .debug_struct("ToolArguments")
                .field("index", index)
                .field("bytes", &fragment.len())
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
    /// Reasoning without the delimiters or visible answer.
    pub reasoning_content: String,
    /// Completed calls in index order with typed object arguments.
    pub tool_calls: Vec<ToolCall>,
    /// Why generation ended, with token counts and timings.
    pub completion: Completion,
}

impl From<ChatOutput> for ChatMessage {
    fn from(output: ChatOutput) -> Self {
        Self::Assistant {
            content: output.content,
            reasoning_content: (!output.reasoning_content.is_empty())
                .then_some(output.reasoning_content),
            tool_calls: output.tool_calls.into_iter().map(Into::into).collect(),
        }
    }
}

/// Shows the text's size, never the text.
impl fmt::Debug for ChatOutput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ChatOutput")
            .field("content_bytes", &self.content.len())
            .field("reasoning_bytes", &self.reasoning_content.len())
            .field("calls", &self.tool_calls.len())
            .field("completion", &self.completion)
            .finish()
    }
}
