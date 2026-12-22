//! The files of one installed model that the chat layer reads.

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::decode::StreamDecoder;
use crate::error::ChatError;
use crate::family::{self, NEUTRAL_SAMPLING, SamplingDefaults};
use crate::conversation::Conversation;
use crate::media::{self, MediaOptions};
use crate::prepare::{self, PreparedConversation, PreparedPrompt};
use crate::prompt_tokenizer::PromptTokenizer;
use crate::request::{ChatRequest, Role};
use crate::template::{ChatTemplate, Turn};

const MODEL_FILE: &str = "model.json";
const TOKENIZER_FILE: &str = "tokenizer/tokenizer.json";
const TEMPLATE_FILE: &str = "tokenizer/chat_template.jinja";
const TOKENIZER_CONFIG: &str = "tokenizer/tokenizer_config.json";

/// Token identities in Splash's Qwen4Exp.hpp and server/chat_format.py.
const QWEN_STOPS: [u32; 2] = [248044, 248046];

/// The part of `model.json` the chat layer reads.
#[derive(Deserialize)]
struct ModelRecord {
    family: String,
}

/// What `add_generation_prompt` appends to a prompt, found once at load.
pub(crate) struct GenerationPrompt {
    /// The appended text.
    pub(crate) text: String,
    /// The appended text's tokens.
    pub(crate) tokens: Vec<u32>,
}

/// A model directory's tokenizer, chat template and family, loaded once and
/// shared by every request. It is immutable after load.
pub struct ModelFiles {
    family: String,
    sampling: SamplingDefaults,
    turn_openings: Vec<Vec<u32>>,
    template: ChatTemplate,
    tokenizer: PromptTokenizer,
    generation: GenerationPrompt,
    thinking_generation: Option<GenerationPrompt>,
    vision: bool,
}

impl ModelFiles {
    /// Loads `tokenizer/tokenizer.json`, `tokenizer/chat_template.jinja` and
    /// `model.json` from `model_dir`, and probes the template for the text its
    /// generation prompt appends. Qwen4 also checks the EOS token named in
    /// `tokenizer/tokenizer_config.json` and the thinking prefix.
    ///
    /// A family the table in this crate does not name loads with the neutral
    /// sampling defaults ([`NEUTRAL_SAMPLING`]) and no turn openings, so its
    /// prompts report zero head tokens.
    pub fn load(model_dir: impl AsRef<Path>) -> Result<Self, ChatError> {
        let model_dir = model_dir.as_ref();
        let record: ModelRecord = serde_json::from_str(&read(model_dir, MODEL_FILE)?).map_err(
            |error| ChatError::ModelJson {
                file: MODEL_FILE,
                reason: error.to_string(),
            },
        )?;
        let tokenizer = PromptTokenizer::load(&read(model_dir, TOKENIZER_FILE)?)?;
        let template = ChatTemplate::compile(&read(model_dir, TEMPLATE_FILE)?)?;
        let profile = family::profile(&record.family);
        let turn_openings = profile
            .map_or(&[][..], |profile| profile.turn_openings)
            .iter()
            .map(|opening| tokenizer.tokens(opening))
            .collect::<Result<Vec<_>, _>>()?;
        let generation = probe_generation_prompt(&template, &tokenizer, false)?;
        let thinking_generation = if profile.is_some() {
            check_qwen_tokenizer(&tokenizer, model_dir)?;
            Some(probe_generation_prompt(&template, &tokenizer, true)?)
        } else {
            None
        };
        let vision = profile.is_some() && media::supports_vision(model_dir, &tokenizer);
        Ok(Self {
            family: record.family,
            sampling: profile.map_or(NEUTRAL_SAMPLING, |profile| profile.sampling),
            turn_openings,
            template,
            tokenizer,
            generation,
            thinking_generation,
            vision,
        })
    }

    /// The model's family, as `model.json` names it.
    #[must_use]
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The tokenizer's vocabulary size: its highest token id plus one.
    #[must_use]
    pub fn vocabulary_size(&self) -> u32 {
        self.tokenizer.vocabulary_size()
    }

    /// The sampling a request gets for the fields it leaves out.
    #[must_use]
    pub fn sampling_defaults(&self) -> SamplingDefaults {
        self.sampling
    }

    /// The text the template's generation prompt appends when thinking is off.
    #[must_use]
    pub fn generation_prompt(&self) -> &str {
        &self.generation.text
    }

    /// The tokens and sampling of the engine request for `request`.
    pub fn prepare(&self, request: &ChatRequest) -> Result<PreparedPrompt, ChatError> {
        prepare::prepare(self, request)
    }

    /// Prepare a conversation with tools and reasoning on a blocking worker.
    ///
    /// # Errors
    /// Rejects invalid options, history or a model outside the served profile.
    pub fn prepare_conversation(
        &self,
        request: &Conversation,
    ) -> Result<PreparedConversation, ChatError> {
        prepare::conversation(
            self,
            request,
            &mut MediaOptions::default(),
            None::<fn(&str, &PreparedConversation)>,
        )
    }

    /// Inspect the exact rendering and dispatch data in memory during preparation.
    /// The callback receives sensitive input and must never log or persist it.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::prepare_conversation`].
    pub fn inspect_conversation(
        &self,
        request: &Conversation,
        inspect: impl FnOnce(&str, &PreparedConversation),
    ) -> Result<PreparedConversation, ChatError> {
        prepare::conversation(self, request, &mut MediaOptions::default(), Some(inspect))
    }

    /// Whether the installed configuration and pad token match the Qwen4 processor.
    /// The caller must also require vision in the live engine's Ready frame.
    #[must_use]
    pub fn supports_vision(&self) -> bool {
        self.vision
    }

    /// Prepare on a blocking worker with the live engine limits and a cancellation
    /// callback. Replace each PDF with its confined worker's page parts first.
    /// The inspector borrows sensitive text and pixels. Never log or persist them.
    ///
    /// # Errors
    /// Returns conversation and media errors before engine dispatch.
    pub fn prepare_with_media(
        &self,
        request: &Conversation,
        options: &mut MediaOptions<'_>,
        inspect: impl FnOnce(&str, &PreparedConversation),
    ) -> Result<PreparedConversation, ChatError> {
        prepare::conversation(self, request, options, Some(inspect))
    }

    /// A decoder for one request's output tokens.
    #[must_use]
    pub fn stream_decoder(&self) -> StreamDecoder {
        StreamDecoder::new(self.tokenizer.tokenizer().clone())
    }

    /// Checks the tokenizer against what the engine's Ready states: every
    /// token id the tokenizer holds is below `vocabulary_size`, and the
    /// tokenizer knows each of `stop_tokens`. A failure is a start error.
    pub fn check_against_engine(
        &self,
        vocabulary_size: u32,
        stop_tokens: &[u32],
    ) -> Result<(), ChatError> {
        let tokenizer = self.vocabulary_size();
        if tokenizer > vocabulary_size {
            return Err(ChatError::VocabularyMismatch {
                tokenizer,
                engine: vocabulary_size,
            });
        }
        let unknown = stop_tokens
            .iter()
            .filter(|&&id| self.tokenizer.tokenizer().id_to_token(id).is_none())
            .count();
        if unknown > 0 {
            return Err(ChatError::UnknownStopTokens {
                unknown,
                total: stop_tokens.len(),
            });
        }
        if self.thinking_generation.is_some()
            && (stop_tokens.len() != QWEN_STOPS.len()
                || !QWEN_STOPS.iter().all(|stop| stop_tokens.contains(stop)))
        {
            return Err(ChatError::TokenizerContract {
                reason: "the model stop texts do not match the engine's stop tokens",
            });
        }
        Ok(())
    }

    pub(crate) fn template(&self) -> &ChatTemplate {
        &self.template
    }

    pub(crate) fn prompt_tokenizer(&self) -> &PromptTokenizer {
        &self.tokenizer
    }

    pub(crate) fn generation(&self) -> &GenerationPrompt {
        &self.generation
    }

    pub(crate) fn thinking_generation(&self) -> Option<&GenerationPrompt> {
        self.thinking_generation.as_ref()
    }

    pub(crate) fn turn_openings(&self) -> &[Vec<u32>] {
        &self.turn_openings
    }
}

impl fmt::Debug for ModelFiles {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ModelFiles")
            .field("family", &self.family)
            .field("vocabulary_size", &self.vocabulary_size())
            .field("sampling", &self.sampling)
            .finish_non_exhaustive()
    }
}

fn read(model_dir: &Path, file: &str) -> Result<String, ChatError> {
    let path = model_dir.join(file);
    std::fs::read_to_string(&path).map_err(|source| ChatError::ModelFile { path, source })
}

fn check_qwen_tokenizer(tokenizer: &PromptTokenizer, model_dir: &Path) -> Result<(), ChatError> {
    let config: serde_json::Value = serde_json::from_str(&read(model_dir, TOKENIZER_CONFIG)?)
        .map_err(|error| ChatError::ModelJson {
            file: TOKENIZER_CONFIG,
            reason: error.to_string(),
        })?;
    let eos = config
        .get("eos_token")
        .and_then(serde_json::Value::as_str)
        .and_then(|text| tokenizer.tokenizer().token_to_id(text));
    if !eos.is_some_and(|id| QWEN_STOPS.contains(&id)) {
        return Err(ChatError::TokenizerContract {
            reason: "the tokenizer EOS must be a model stop token",
        });
    }
    for (text, expected) in [
        ("<|endoftext|>", 248044),
        ("<|im_end|>", 248046),
        ("<tool_call>", 248058),
        ("</tool_call>", 248059),
        ("<think>", 248068),
        ("</think>", 248069),
    ] {
        if tokenizer.tokenizer().token_to_id(text) != Some(expected)
            || tokenizer.tokens(text)? != [expected]
        {
            return Err(ChatError::TokenizerContract {
                reason: "a Qwen4 control tag does not encode as its native token",
            });
        }
    }
    Ok(())
}

/// What `add_generation_prompt` appends, as upstream's start-up probe finds
/// it (`chat_templates._generation_prompt`): each probe conversation must
/// render without the generation prompt as a prefix of its render with it,
/// and all must gain the same, non-empty text.
fn probe_generation_prompt(
    template: &ChatTemplate,
    tokenizer: &PromptTokenizer,
    enable_thinking: bool,
) -> Result<GenerationPrompt, ChatError> {
    let mut found: Option<String> = None;
    for probe in [question(), follow_up()] {
        let prompt = template.render(&probe, true, enable_thinking)?;
        let history = template.render(&probe, false, enable_thinking)?;
        let appended = prompt
            .strip_prefix(history.as_str())
            .ok_or(ChatError::TemplateContract {
                reason: "the generation prompt must be appended to the rendered history",
            })?;
        if found.as_deref().is_some_and(|text| text != appended) {
            return Err(ChatError::TemplateContract {
                reason: "the generation prompt must not depend on the conversation",
            });
        }
        found = Some(appended.to_owned());
    }
    let text = found.unwrap_or_default();
    if text.is_empty() {
        return Err(ChatError::TemplateContract {
            reason: "the template must append an assistant generation prefix",
        });
    }
    let tokens = tokenizer.tokens(&text)?;
    Ok(GenerationPrompt { text, tokens })
}

fn turn(role: Role, content: &str) -> Turn {
    Turn {
        role: role.as_str(),
        content: content.to_owned(),
    }
}

/// A probe conversation: one question.
fn question() -> Vec<Turn> {
    vec![turn(Role::User, "Hello")]
}

/// A probe conversation: a follow-up after an answer, under a system message.
fn follow_up() -> Vec<Turn> {
    vec![
        turn(Role::System, "Be brief."),
        turn(Role::User, "Hello"),
        turn(Role::Assistant, "Hi."),
        turn(Role::User, "And then?"),
    ]
}
