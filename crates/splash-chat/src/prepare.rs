//! Request preparation: a chat request to the tokens and sampling of an
//! engine request.
//!
//! Follows upstream's `Frontend` (`server/frontend.py`) and
//! `chat_messages.normalize_messages`.

use std::fmt;

use crate::error::ChatError;
use crate::media::{self, MediaOptions, PreparedImage};
use crate::model_files::ModelFiles;
use crate::prompt_tokenizer::to_u32;
use crate::request::{ChatRequest, Message, Role};
use crate::sampling::{self, ResolvedSampling};
use crate::template::Turn;
use crate::{ChatMessage, ConstraintPlan, Conversation, ReasoningEffort, ToolPolicy, render};

/// Tokens, sampling and request-specific rules needed through terminal output.
pub struct PreparedConversation {
    /// Engine prompt and sampling.
    pub prompt: PreparedPrompt,
    /// One entry per image in expanded prompt order, including PDF pages.
    pub images: Vec<PreparedImage>,
    /// Declaration and selection policy for constraints and projection.
    pub policy: ToolPolicy,
    /// Request-local grammar and independent final-answer validator.
    pub constraints: ConstraintPlan,
    /// Resolved effort after applying the Qwen4 aliases and explicit switch.
    pub reasoning_effort: ReasoningEffort,
    /// Whether the generation prefix has opened a reasoning span.
    pub thinking: bool,
    /// Maximum reasoning tokens, absent for an uncapped or disabled span.
    pub thinking_token_budget: Option<u32>,
    /// Stop sequences to apply to streamed output.
    pub stop: Vec<String>,
    /// Whether the engine should ignore its stop tokens.
    pub ignore_eos: bool,
}

impl fmt::Debug for PreparedConversation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreparedConversation")
            .field("prompt", &self.prompt)
            .field("image_count", &self.images.len())
            .field("policy", &self.policy)
            .field("reasoning_effort", &self.reasoning_effort)
            .field("thinking", &self.thinking)
            .field("thinking_token_budget", &self.thinking_token_budget)
            .field("stop_count", &self.stop.len())
            .field("ignore_eos", &self.ignore_eos)
            .finish()
    }
}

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
    let sampling = sampling::resolve(&request.sampling, model.sampling_defaults())?;
    let max_output_tokens = max_output_tokens(request.max_tokens, "max_tokens")?;
    let turns = turns(model, &request.messages)?;
    let rendered = model.template().render(&turns, true, false)?;
    let generation = model.generation();
    let opens_with_system = turns.first().is_some_and(|turn| turn.role == Role::System.as_str());
    tokenize(model, &rendered, generation, opens_with_system, sampling, max_output_tokens)
}

pub(crate) fn conversation(
    model: &ModelFiles,
    request: &Conversation,
    media: &mut MediaOptions<'_>,
    inspect: Option<impl FnOnce(&str, &PreparedConversation)>,
) -> Result<PreparedConversation, ChatError> {
    let sampling = sampling::resolve(&request.sampling, model.sampling_defaults())?;
    let max_output_tokens = match request.max_completion_tokens {
        Some(limit) => max_output_tokens(Some(limit), "max_completion_tokens")?,
        None => max_output_tokens(request.max_tokens, "max_tokens")?,
    };
    validate_stops(&request.stop)?;
    let validated = request.validate()?;
    if request.ignore_eos && (validated.policy.constrained() || request.response_format.structured()) {
        return Err(ChatError::InvalidField {
            field: "ignore_eos",
            requirement: "false for constrained tool generation or structured output",
        });
    }
    let open = model.thinking_generation().ok_or(ChatError::TemplateContract {
        reason: "the model lacks a supported reasoning and tool format",
    })?;
    let mut images = media::prepare(model, &validated, media)?;
    let (rendered, reasoning_effort) = render::conversation(model, &validated, &request.thinking)?;
    let thinking = reasoning_effort != ReasoningEffort::None;
    let constraints = ConstraintPlan::compile(&validated.policy, &request.response_format, thinking)?;
    let generation = if thinking { open } else { model.generation() };
    let has_head = !validated.policy.declarations().is_empty()
        || matches!(validated.messages.first(), Some(ChatMessage::System { .. }));
    let mut prompt = tokenize(model, &rendered, generation, has_head, sampling, max_output_tokens)?;
    media::expand(&mut prompt.tokens, &mut images, media.max_context)?;
    let thinking_token_budget = request
        .thinking
        .thinking_token_budget
        .filter(|&cap| thinking && cap >= 0)
        .map(|cap| u32::try_from(cap).unwrap_or(u32::MAX));
    let prepared = PreparedConversation {
        prompt,
        images,
        policy: validated.policy,
        constraints,
        reasoning_effort,
        thinking,
        thinking_token_budget,
        stop: request.stop.clone(),
        ignore_eos: request.ignore_eos,
    };
    if let Some(inspect) = inspect {
        inspect(&model.prompt_tokenizer().unquoted(&rendered), &prepared);
    }
    Ok(prepared)
}

fn validate_stops(stops: &[String]) -> Result<(), ChatError> {
    // Splash server/output.py counts Unicode characters, not UTF-8 bytes.
    const MAX_STOP_CHARACTERS: usize = 16 * 1024;
    if stops.len() > 4 || stops.iter().any(String::is_empty) {
        return Err(ChatError::InvalidField {
            field: "stop",
            requirement: "up to four non-empty strings",
        });
    }
    if stops.iter().any(|stop| stop.chars().count() > MAX_STOP_CHARACTERS) {
        return Err(ChatError::InvalidField {
            field: "stop",
            requirement: "at most 16384 characters per sequence",
        });
    }
    Ok(())
}

fn tokenize(
    model: &ModelFiles,
    rendered: &str,
    generation: &crate::model_files::GenerationPrompt,
    has_head: bool,
    sampling: ResolvedSampling,
    max_output_tokens: Option<u32>,
) -> Result<PreparedPrompt, ChatError> {
    if !rendered.ends_with(generation.text.as_str()) {
        return Err(ChatError::TemplateContract {
            reason: "the prompt must end with the assistant generation prefix",
        });
    }
    let tokens = model.prompt_tokenizer().tokens(rendered)?;
    let generation_prompt_tokens = if generation.tokens.len() < tokens.len()
        && tokens.ends_with(&generation.tokens)
    {
        to_u32(generation.tokens.len())
    } else {
        0
    };
    let head_tokens = if has_head {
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
fn max_output_tokens(requested: Option<i64>, field: &'static str) -> Result<Option<u32>, ChatError> {
    match requested {
        None => Ok(None),
        Some(value) if value > 0 => Ok(Some(u32::try_from(value).unwrap_or(u32::MAX))),
        Some(_) => Err(ChatError::InvalidField {
            field,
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
