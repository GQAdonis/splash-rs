//! Thinking controls are independent from preservation of prior reasoning.

use std::fmt;
use std::str::FromStr;

use serde_json::{Map, Value};

use crate::ChatError;

/// Efforts accepted by Splash before a model applies its own aliases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReasoningEffort {
    /// Disable thinking unless explicitly enabled.
    None,
    /// Minimal effort.
    Minimal,
    /// Low effort.
    Low,
    /// Medium effort.
    Medium,
    /// High effort.
    High,
    /// Extra high effort.
    XHigh,
    /// Maximum effort.
    Max,
}

impl FromStr for ReasoningEffort {
    type Err = ChatError;

    fn from_str(name: &str) -> Result<Self, ChatError> {
        match name {
            "off" | "none" => Ok(Self::None),
            "minimal" => Ok(Self::Minimal),
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "xhigh" => Ok(Self::XHigh),
            "max" => Ok(Self::Max),
            _ => Err(ChatError::InvalidField {
                field: "reasoning_effort",
                requirement: "a supported reasoning effort",
            }),
        }
    }
}

impl ReasoningEffort {
    /// Canonical spelling passed to the template before alias resolution.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::XHigh => "xhigh",
            Self::Max => "max",
        }
    }
}

/// Caller-supplied controls. An absent setting leaves the model default intact.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ThinkingOptions {
    /// Requested reasoning effort.
    pub reasoning_effort: Option<ReasoningEffort>,
    /// An explicit switch outranks the requested effort.
    pub enable_thinking: Option<bool>,
    /// Whether to include earlier assistant reasoning in the prompt.
    pub preserve_thinking: Option<bool>,
    /// Token limit for reasoning. A value of -1 removes the limit.
    pub thinking_token_budget: Option<i64>,
    /// Additional variables for the installed template.
    pub chat_template_kwargs: Map<String, Value>,
}

impl fmt::Debug for ThinkingOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ThinkingOptions")
            .field("reasoning_effort", &self.reasoning_effort)
            .field("enable_thinking", &self.enable_thinking)
            .field("preserve_thinking", &self.preserve_thinking)
            .field("thinking_token_budget", &self.thinking_token_budget)
            .field("variables", &self.chat_template_kwargs.len())
            .finish()
    }
}

impl ThinkingOptions {
    /// Validate the request and merge the two explicit switches. Keep an
    /// absent switch distinct from an effort-derived template default.
    pub(crate) fn explicit_switch(&self) -> Result<Option<bool>, ChatError> {
        if self.thinking_token_budget.is_some_and(|budget| budget < -1) {
            return Err(ChatError::InvalidField {
                field: "thinking_token_budget",
                requirement: "a non-negative integer or -1 for no cap",
            });
        }
        if self.chat_template_kwargs.keys().any(|key| {
            matches!(
                key.as_str(),
                "add_generation_prompt"
                    | "chat_template"
                    | "continue_final_message"
                    | "conversation"
                    | "documents"
                    | "messages"
                    | "return_dict"
                    | "tokenize"
                    | "tools"
            )
        }) {
            return Err(ChatError::InvalidField {
                field: "chat_template_kwargs",
                requirement: "free of reserved template variables",
            });
        }
        match self.chat_template_kwargs.get("enable_thinking") {
            None | Some(Value::Null) => Ok(self.enable_thinking),
            Some(Value::Bool(flag)) if self.enable_thinking.is_none_or(|top| top == *flag) => {
                Ok(Some(*flag))
            }
            _ => Err(ChatError::InvalidField {
                field: "chat_template_kwargs.enable_thinking",
                requirement: "a boolean consistent with enable_thinking",
            }),
        }
    }
}
