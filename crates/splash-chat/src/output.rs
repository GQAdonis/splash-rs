//! One assembly path for projected tokens and indexed deltas from a host.
//! A header and partial arguments are never an executable invocation.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde_json::{Map, Value};

use crate::argument::within_depth;
use crate::tools::is_tag_name;
use crate::{CallArguments, ChatError, ChatMessage, HistoryCall};

/// The terminal reason a client can act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFinish {
    /// Model stop or a client stop sequence.
    Stop,
    /// Output limit reached.
    Length,
    /// Completed invocations with object arguments.
    ToolCalls,
}

/// Ordered output events. A call's first event supplies its ID and function.
/// Argument text is a fragment of the JSON object, not a complete value.
#[derive(Clone, PartialEq, Eq)]
pub enum OutputDelta {
    /// Visible answer text.
    Content(String),
    /// Private reasoning.
    Reasoning(String),
    /// Start a call at its response-local index.
    ToolStart {
        /// Zero-based call index.
        index: usize,
        /// ID to echo on replay.
        id: String,
        /// Function name.
        name: String,
    },
    /// Extend only the named index, even if another call intervened.
    ToolArguments {
        /// Call index from its header.
        index: usize,
        /// UTF-8 fragment of the JSON arguments.
        fragment: String,
    },
}

impl fmt::Debug for OutputDelta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Content(text) => f.debug_tuple("ContentBytes").field(&text.len()).finish(),
            Self::Reasoning(text) => f.debug_tuple("ReasoningBytes").field(&text.len()).finish(),
            Self::ToolStart { index, .. } => f.debug_tuple("ToolStart").field(index).finish(),
            Self::ToolArguments { index, fragment } => f
                .debug_struct("ToolArguments")
                .field("index", index)
                .field("bytes", &fragment.len())
                .finish(),
        }
    }
}

/// A complete invocation after the response's terminal event.
#[derive(Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// Zero-based position in the assistant turn.
    pub index: usize,
    /// Identifier used by the result message.
    pub id: String,
    /// Function name.
    pub name: String,
    /// Typed arguments in the order emitted.
    pub arguments: Map<String, Value>,
}

impl fmt::Debug for ToolCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToolCall")
            .field("index", &self.index)
            .field("parameters", &self.arguments.len())
            .finish_non_exhaustive()
    }
}

impl From<ToolCall> for HistoryCall {
    fn from(call: ToolCall) -> Self {
        Self {
            id: Some(call.id),
            name: call.name,
            arguments: CallArguments::Object(call.arguments),
        }
    }
}

/// The assembled response. Usage and timing are supplied by the host.
#[derive(Clone, PartialEq, Eq)]
pub struct Output {
    /// Text for the user.
    pub content: String,
    /// Private model reasoning.
    pub reasoning_content: String,
    /// Completed invocations in index order.
    pub tool_calls: Vec<ToolCall>,
    /// Terminal reason.
    pub finish: OutputFinish,
}

impl fmt::Debug for Output {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Output")
            .field("content_bytes", &self.content.len())
            .field("reasoning_bytes", &self.reasoning_content.len())
            .field("calls", &self.tool_calls.len())
            .field("finish", &self.finish)
            .finish()
    }
}

impl From<Output> for ChatMessage {
    fn from(output: Output) -> Self {
        Self::Assistant {
            content: output.content,
            reasoning_content: (!output.reasoning_content.is_empty())
                .then_some(output.reasoning_content),
            tool_calls: output.tool_calls.into_iter().map(HistoryCall::from).collect(),
        }
    }
}

struct PendingCall {
    id: String,
    name: String,
    arguments: String,
}

/// Per-response accumulator shared with Attach. Drop it on a stream error.
/// Only [`Self::finish`] can turn its pending fragments into invocations.
#[derive(Default)]
pub struct OutputCollector {
    content: String,
    reasoning: String,
    calls: BTreeMap<usize, PendingCall>,
    ids: HashSet<String>,
}

impl fmt::Debug for OutputCollector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OutputCollector")
            .field("pending_calls", &self.calls.len())
            .finish_non_exhaustive()
    }
}

impl OutputCollector {
    /// Apply one delta in arrival order. Split a combined header and initial
    /// arguments into a start followed by an argument event.
    ///
    /// # Errors
    /// Rejects ambiguous identifiers, duplicate headers and orphan fragments.
    pub fn push(&mut self, delta: &OutputDelta) -> Result<(), ChatError> {
        match delta {
            OutputDelta::Content(text) => self.content.push_str(text),
            OutputDelta::Reasoning(text) => self.reasoning.push_str(text),
            OutputDelta::ToolStart { index, id, name } => {
                if id.is_empty() || !is_tag_name(name) || self.calls.contains_key(index)
                    || !self.ids.insert(id.clone())
                {
                    return Err(invalid("invalid or repeated call identity"));
                }
                self.calls.insert(*index, PendingCall {
                    id: id.clone(),
                    name: name.clone(),
                    arguments: String::new(),
                });
            }
            OutputDelta::ToolArguments { index, fragment } => self.calls
                .get_mut(index)
                .ok_or_else(|| invalid("argument fragment precedes call header"))?
                .arguments
                .push_str(fragment),
        }
        Ok(())
    }

    /// Finalize once, after a successful terminal event. A length cutoff
    /// cannot authorize execution, even if the final fragment parses.
    ///
    /// # Errors
    /// Rejects a success with missing indices, missing calls or malformed arguments.
    pub fn finish(self, finish: OutputFinish) -> Result<Output, ChatError> {
        let mut tool_calls = Vec::new();
        match finish {
            OutputFinish::ToolCalls => {
                if self.calls.is_empty() {
                    return Err(invalid("missing calls at tool completion"));
                }
                for (index, call) in self.calls {
                    if index != tool_calls.len() {
                        return Err(invalid("missing call index"));
                    }
                    let arguments: Value = serde_json::from_str(&call.arguments)
                        .map_err(|_| invalid("incomplete or invalid arguments"))?;
                    if !within_depth(&arguments, 1) {
                        return Err(invalid("arguments exceed nesting limit"));
                    }
                    let Value::Object(arguments) = arguments else {
                        return Err(invalid("arguments must be an object"));
                    };
                    tool_calls.push(ToolCall { index, id: call.id, name: call.name, arguments });
                }
            }
            OutputFinish::Stop if !self.calls.is_empty() => {
                return Err(invalid("call fragments without tool completion"));
            }
            OutputFinish::Stop | OutputFinish::Length => {}
        }
        Ok(Output {
            content: self.content,
            reasoning_content: self.reasoning,
            tool_calls,
            finish,
        })
    }

    /// Only the token projector can establish that a client stop interrupted
    /// an open invocation. On the wire this is a stop, not a token limit.
    pub(crate) fn interrupted(mut self) -> Result<Output, ChatError> {
        self.calls.clear();
        self.finish(OutputFinish::Stop)
    }
}

pub(crate) fn invalid(reason: &'static str) -> ChatError {
    ChatError::InvalidOutput { reason }
}
