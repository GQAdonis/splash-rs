//! HTTP-independent input to request preparation. Bind tool replies within
//! their own turn before handing any messages to the template.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::{
    CallArguments, ChatError, HistoryCall, ResponseFormat, SamplingOptions, ThinkingOptions, Tool,
    ToolChoice, ToolPolicy,
};

/// A user or tool message keeps text and inline media in their original order.
/// Payloads remain opaque until media preparation validates and decodes them.
#[derive(Clone, PartialEq, Eq)]
pub enum ContentPart {
    /// Text, including input text, output text and refusal text.
    Text(String),
    /// An inline image data URL.
    Image(String),
    /// Inline PDF file data.
    Pdf(String),
}

impl fmt::Debug for ContentPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, data) = match self {
            Self::Text(data) => ("Text", data),
            Self::Image(data) => ("Image", data),
            Self::Pdf(data) => ("Pdf", data),
        };
        f.debug_struct(kind).field("bytes", &data.len()).finish()
    }
}

/// A message with only the fields applicable to its role.
#[derive(Clone, PartialEq, Eq)]
pub enum ChatMessage {
    /// System and developer messages can also declare functions.
    System {
        /// Instruction text.
        content: String,
        /// Declarations made at this point in the conversation.
        tools: Vec<Tool>,
    },
    /// User input in presentation order.
    User(Vec<ContentPart>),
    /// Previous model output, keeping all three channels separate.
    Assistant {
        /// Visible answer, empty for a call-only message.
        content: String,
        /// Private reasoning, including an explicitly empty value.
        reasoning_content: Option<String>,
        /// Calls in their original index order.
        tool_calls: Vec<HistoryCall>,
    },
    /// A result bound to a specific prior call, regardless of arrival order.
    Tool {
        /// ID supplied by the preceding assistant turn.
        tool_call_id: String,
        /// Result parts in presentation order.
        content: Vec<ContentPart>,
    },
}

impl ChatMessage {
    /// Select the string reasoning fallback only when reasoning_content is absent.
    #[must_use]
    pub fn assistant(
        content: String,
        reasoning_content: Option<String>,
        reasoning: Option<String>,
        tool_calls: Vec<HistoryCall>,
    ) -> Self {
        Self::Assistant {
            content,
            reasoning_content: reasoning_content.or(reasoning),
            tool_calls,
        }
    }
}

impl fmt::Debug for ChatMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System { content, tools } => f
                .debug_struct("System")
                .field("content_bytes", &content.len())
                .field("tools", &tools.len())
                .finish(),
            Self::User(parts) => f.debug_struct("User").field("parts", &parts.len()).finish(),
            Self::Assistant {
                content,
                reasoning_content,
                tool_calls,
            } => f
                .debug_struct("Assistant")
                .field("content_bytes", &content.len())
                .field("reasoning_bytes", &reasoning_content.as_ref().map(String::len))
                .field("calls", &tool_calls.len())
                .finish(),
            Self::Tool { content, .. } => f
                .debug_struct("Tool")
                .field("parts", &content.len())
                .finish(),
        }
    }
}

/// Generation input after model selection. Transport and stream options
/// belong to the caller. Text-only hosts can still use [`crate::ChatRequest`].
#[derive(Clone, Default, PartialEq)]
pub struct Conversation {
    /// History from oldest to newest.
    pub messages: Vec<ChatMessage>,
    /// Top-level declarations, followed at preparation by system tools.
    pub tools: Vec<Tool>,
    /// Which tools the model can use on this turn.
    pub tool_choice: ToolChoice,
    /// Defaults to true except for a named choice.
    pub parallel_tool_calls: Option<bool>,
    /// Required format of a non-tool answer.
    pub response_format: ResponseFormat,
    /// Reasoning and template controls.
    pub thinking: ThinkingOptions,
    /// Sampling overrides.
    pub sampling: SamplingOptions,
    /// Preferred output limit.
    pub max_completion_tokens: Option<i64>,
    /// Output limit when max_completion_tokens is absent.
    pub max_tokens: Option<i64>,
    /// Text sequences that terminate the response.
    pub stop: Vec<String>,
    /// Continue after model stop tokens.
    pub ignore_eos: bool,
}

impl fmt::Debug for Conversation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Conversation")
            .field("messages", &self.messages.len())
            .field("tools", &self.tools.len())
            .field("tool_choice", &self.tool_choice)
            .field("stop_count", &self.stop.len())
            .finish_non_exhaustive()
    }
}

/// The immutable, ordered inputs shared by rendering and tool selection.
#[derive(Debug)]
pub struct ValidatedConversation<'a> {
    pub(crate) messages: Vec<&'a ChatMessage>,
    pub(crate) policy: ToolPolicy,
    pub(crate) enable_thinking: Option<bool>,
}

impl<'a> ValidatedConversation<'a> {
    /// Replay order. Text results follow their call order and result groups
    /// containing media stay in the order in which the media was supplied.
    #[must_use]
    pub fn messages(&self) -> &[&'a ChatMessage] {
        &self.messages
    }

    /// Shared policy for declarations, constraints and projection.
    #[must_use]
    pub fn policy(&self) -> &ToolPolicy {
        &self.policy
    }

    /// Explicit switch after reconciling top-level and template values.
    #[must_use]
    pub fn enable_thinking(&self) -> Option<bool> {
        self.enable_thinking
    }
}

impl Conversation {
    /// Bind history by ID and resolve the declarations and template controls.
    ///
    /// # Errors
    /// Rejects malformed conversations, ambiguous result bindings, conflicting
    /// thinking switches and invalid tool selections before inference.
    pub fn validate(&self) -> Result<ValidatedConversation<'_>, ChatError> {
        let enable_thinking = self.thinking.explicit_switch()?;
        if self.messages.is_empty() {
            return Err(invalid("messages must not be empty"));
        }
        let mut messages = Vec::with_capacity(self.messages.len());
        let mut declarations = self.tools.clone();
        let mut has_user = false;
        let mut history = self.messages.iter().peekable();
        while let Some(message) = history.next() {
            messages.push(message);
            match message {
                ChatMessage::User(_) => has_user = true,
                ChatMessage::System { tools, .. } => declarations.extend_from_slice(tools),
                ChatMessage::Assistant { tool_calls, .. } => {
                    let results = std::iter::from_fn(|| {
                        history.next_if(|item| matches!(item, ChatMessage::Tool { .. }))
                    });
                    bind_results(tool_calls, results, &mut messages)?;
                }
                ChatMessage::Tool { .. } => {
                    return Err(invalid("tool result has no preceding assistant call"));
                }
            }
        }
        if !has_user {
            return Err(invalid("messages must include a user message"));
        }
        let policy = ToolPolicy::resolve(declarations, &self.tool_choice, self.parallel_tool_calls)?;
        Ok(ValidatedConversation {
            messages,
            policy,
            enable_thinking,
        })
    }
}

/// A result can only answer one complete call from the immediately preceding
/// assistant. Match in linear time without copying payloads or comparing names.
fn bind_results<'a>(
    calls: &[HistoryCall],
    results: impl Iterator<Item = &'a ChatMessage>,
    ordered: &mut Vec<&'a ChatMessage>,
) -> Result<(), ChatError> {
    let mut replies = HashMap::new();
    let mut arrival = Vec::new();
    let mut media = false;
    for result in results {
        if let ChatMessage::Tool { tool_call_id, content } = result {
            if replies.insert(tool_call_id.as_str(), result).is_some() {
                return Err(invalid("duplicate tool result id"));
            }
            media |= content.iter().any(|part| !matches!(part, ContentPart::Text(_)));
            arrival.push(result);
        }
    }
    let mut seen = HashSet::with_capacity(calls.len());
    for call in calls {
        // Splash accepts historical messages from providers which omit IDs.
        // A call without an ID cannot satisfy an explicitly linked reply.
        let Some(id) = call.id.as_deref() else {
            continue;
        };
        if id.is_empty() || !seen.insert(id) {
            return Err(invalid("empty or duplicate tool call id"));
        }
        // The caller may have only a prefix of a parallel exchange.
        if matches!(call.arguments, CallArguments::Object(_)) {
            let result = replies.remove(id);
            if !media {
                ordered.extend(result);
            }
        }
    }
    if !replies.is_empty() {
        return Err(invalid("tool result does not match a complete call"));
    }
    // Media is collected in presentation order, so preserve that order for
    // the entire run just as the Qwen4 template does.
    if media {
        ordered.extend(arrival);
    }
    Ok(())
}

fn invalid(reason: &'static str) -> ChatError {
    ChatError::InvalidMessages { reason }
}
