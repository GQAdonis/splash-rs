//! Request preparation: a chat request to the tokens and sampling of an
//! engine request.
//!
//! Follows upstream's `Frontend` (`server/frontend.py`) and
//! `chat_messages.normalize_messages` for the fields Phase 1 serves.

use std::fmt;

use crate::error::ChatError;
use crate::model_files::ModelFiles;
use crate::prompt_tokenizer::to_u32;
use crate::request::{ChatRequest, Message, Role};
use crate::sampling::{self, ResolvedSampling};
use crate::template::Turn;

/// What an engine request needs from a chat request.
#[derive(Clone, PartialEq)]
pub struct PreparedPrompt {
    /// The prompt's token ids, each below the tokenizer's vocabulary size.
    pub tokens: Vec<u32>,
    /// How many of the prompt's last tokens are the template's generation
    /// prompt; zero where the prompt's end does not tokenize as that text.
    pub generation_prompt_tokens: u32,
    /// How many of the prompt's first tokens come before the first turn that
    /// is not the system's; zero where the conversation opens with no system
    /// message.
    pub head_tokens: u32,
    /// The sampling parameters after family defaults and range checks.
    pub sampling: ResolvedSampling,
    /// The output budget the request named; `None` generates to the end of
    /// the context window. [`PreparedPrompt::output_budget`] settles it
    /// against the engine's context window.
    pub max_output_tokens: Option<u32>,
}

impl PreparedPrompt {
    /// The output token budget for a context window of `max_context_tokens`
    /// (the engine's Ready states it): the request's budget, at most what the
    /// prompt leaves of the window, and all of that where the request named
    /// none. Fails where the prompt leaves no room.
    pub fn output_budget(&self, max_context_tokens: u32) -> Result<u32, ChatError> {
        let prompt_tokens = to_u32(self.tokens.len());
        if prompt_tokens >= max_context_tokens {
            return Err(ChatError::ContextLength {
                prompt_tokens,
                limit: max_context_tokens.saturating_sub(1),
            });
        }
        let remaining = max_context_tokens - prompt_tokens;
        Ok(self
            .max_output_tokens
            .map_or(remaining, |requested| requested.min(remaining)))
    }
}

/// Shows counts and sampling, never the token ids.
impl fmt::Debug for PreparedPrompt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreparedPrompt")
            .field("prompt_tokens", &self.tokens.len())
            .field("generation_prompt_tokens", &self.generation_prompt_tokens)
            .field("head_tokens", &self.head_tokens)
            .field("sampling", &self.sampling)
            .field("max_output_tokens", &self.max_output_tokens)
            .finish()
    }
}

/// Prepares `request` against the files of `model`.
pub(crate) fn prepare(
    model: &ModelFiles,
    request: &ChatRequest,
) -> Result<PreparedPrompt, ChatError> {
    if let Some(&field) = request.unsupported.first() {
        return Err(ChatError::Unsupported { field });
    }
    let sampling = sampling::resolve(&request.sampling, model.sampling_defaults())?;
    let max_output_tokens = max_output_tokens(request.max_tokens)?;
    let turns = turns(model, &request.messages)?;
    let rendered = model.template().render(&turns, true)?;
    let generation = model.generation();
    if !rendered.ends_with(generation.text.as_str()) {
        return Err(ChatError::TemplateContract {
            reason: "the prompt must end with the assistant generation prefix",
        });
    }
    let tokens = model.prompt_tokenizer().tokens(&rendered)?;
    let generation_prompt_tokens = if generation.tokens.len() < tokens.len()
        && tokens.ends_with(&generation.tokens)
    {
        to_u32(generation.tokens.len())
    } else {
        0
    };
    let opens_with_system = turns.first().is_some_and(|turn| turn.role == Role::System.as_str());
    let head_tokens = if opens_with_system {
        head_tokens(&tokens, model.turn_openings())
    } else {
        0
    };
    Ok(PreparedPrompt {
        tokens,
        generation_prompt_tokens,
        head_tokens,
        sampling,
        max_output_tokens,
    })
}

/// The request's output budget: a positive integer, held to the frame's u32.
fn max_output_tokens(requested: Option<i64>) -> Result<Option<u32>, ChatError> {
    match requested {
        None => Ok(None),
        Some(value) if value > 0 => Ok(Some(u32::try_from(value).unwrap_or(u32::MAX))),
        Some(_) => Err(ChatError::InvalidField {
            field: "max_tokens",
            requirement: "a positive integer",
        }),
    }
}

/// The conversation as the template reads it: the system messages that open
/// it merged into one, their non-empty texts joined by a blank line, and every
/// text quoted so that none of it reads as a token the tokenizer adds.
fn turns(model: &ModelFiles, messages: &[Message]) -> Result<Vec<Turn>, ChatError> {
    if messages.is_empty() {
        return Err(ChatError::InvalidMessages {
            reason: "messages must not be empty",
        });
    }
    if !messages.iter().any(|message| message.role == Role::User) {
        return Err(ChatError::InvalidMessages {
            reason: "messages must include a user message",
        });
    }
    let tokenizer = model.prompt_tokenizer();
    let leading = messages
        .iter()
        .take_while(|message| message.role == Role::System)
        .count();
    let (system, rest) = messages.split_at(leading);
    let mut turns = Vec::with_capacity(rest.len() + 1);
    if !system.is_empty() {
        let merged = system
            .iter()
            .filter(|message| !message.content.is_empty())
            .map(|message| tokenizer.quote(&message.content))
            .collect::<Vec<_>>()
            .join("\n\n");
        turns.push(Turn {
            role: Role::System.as_str(),
            content: merged,
        });
    }
    turns.extend(rest.iter().map(|message| Turn {
        role: message.role.as_str(),
        content: tokenizer.quote(&message.content),
    }));
    Ok(turns)
}

/// Where the prompt's head ends: the first place the tokens of a turn opening
/// occur, zero where none does.
fn head_tokens(tokens: &[u32], openings: &[Vec<u32>]) -> u32 {
    openings
        .iter()
        .filter(|opening| !opening.is_empty())
        .filter_map(|opening| {
            tokens
                .windows(opening.len())
                .position(|window| window == opening.as_slice())
        })
        .min()
        .map_or(0, to_u32)
}
