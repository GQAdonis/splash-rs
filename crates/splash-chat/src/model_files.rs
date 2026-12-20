//! The files of one installed model that the chat layer reads.

use std::fmt;
use std::path::Path;

use serde::Deserialize;

use crate::decode::StreamDecoder;
use crate::error::ChatError;
use crate::family::{self, NEUTRAL_SAMPLING, SamplingDefaults};
use crate::prepare::{self, PreparedPrompt};
use crate::prompt_tokenizer::PromptTokenizer;
use crate::request::{ChatRequest, Role};
use crate::template::{ChatTemplate, Turn};

const MODEL_FILE: &str = "model.json";
const TOKENIZER_FILE: &str = "tokenizer/tokenizer.json";
const TEMPLATE_FILE: &str = "tokenizer/chat_template.jinja";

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
}

impl ModelFiles {
    /// Loads `tokenizer/tokenizer.json`, `tokenizer/chat_template.jinja` and
    /// `model.json` from `model_dir`, and probes the template for the text its
    /// generation prompt appends.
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
        let generation = probe_generation_prompt(&template, &tokenizer)?;
        Ok(Self {
            family: record.family,
            sampling: profile.map_or(NEUTRAL_SAMPLING, |profile| profile.sampling),
            turn_openings,
            template,
            tokenizer,
            generation,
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

    /// The text every prepared prompt ends with: what the template's
    /// generation prompt appends when thinking is off.
    #[must_use]
    pub fn generation_prompt(&self) -> &str {
        &self.generation.text
    }

    /// The tokens and sampling of the engine request for `request`.
    pub fn prepare(&self, request: &ChatRequest) -> Result<PreparedPrompt, ChatError> {
        prepare::prepare(self, request)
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

/// What `add_generation_prompt` appends, as upstream's start-up probe finds
/// it (`chat_templates._generation_prompt`): each probe conversation must
/// render without the generation prompt as a prefix of its render with it,
/// and all must gain the same, non-empty text.
fn probe_generation_prompt(
    template: &ChatTemplate,
    tokenizer: &PromptTokenizer,
) -> Result<GenerationPrompt, ChatError> {
    let mut found: Option<String> = None;
    for probe in [question(), follow_up()] {
        let prompt = template.render(&probe, true)?;
        let history = template.render(&probe, false)?;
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
