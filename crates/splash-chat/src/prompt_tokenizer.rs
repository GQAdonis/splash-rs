//! Prompt tokenization in which only the text the chat template wrote reads as
//! a token the tokenizer adds.
//!
//! A tokenizer finds an added token wherever the text spells it, so a
//! `<|im_end|>` a message only quotes would reach the model as the end of its
//! turn. This follows upstream's `server/tokenization.py` `PromptTokenizer`:
//! [`PromptTokenizer::quote`] sets a mark inside every added token that begins
//! in text a client sent, before the template renders it, and
//! [`PromptTokenizer::tokens`] reads the rendered prompt between two of the
//! tokens the template wrote as ordinary text, a marked token as its
//! characters. Upstream's token reuse across requests is a cache and is left
//! out.

use std::borrow::Cow;

use serde::Deserialize;
use serde_json::Value;
use tokenizers::{EncodeOptions, Token, Tokenizer};

use crate::error::ChatError;
use crate::json_span::top_level_value;
use crate::sampling::random_u64;

const TOKENIZER_FILE: &str = "tokenizer/tokenizer.json";

/// The parts of `tokenizer.json` the chat layer reads itself. The vocabulary
/// and merges are skipped.
#[derive(Deserialize)]
struct TokenizerDocument {
    #[serde(default)]
    version: Option<String>,
    #[serde(default)]
    added_tokens: Vec<AddedTokenEntry>,
    #[serde(default)]
    normalizer: Option<Value>,
    #[serde(default)]
    piece_normalizer: Option<Value>,
    #[serde(default)]
    pre_tokenizer: Option<Value>,
    model: ModelEntry,
}

#[derive(Deserialize)]
struct ModelEntry {
    #[serde(default, rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    dropout: Option<f64>,
    #[serde(default)]
    byte_level: Option<bool>,
}

#[derive(Deserialize)]
struct AddedTokenEntry {
    id: u32,
    content: String,
    #[serde(default)]
    special: bool,
    #[serde(default)]
    single_word: bool,
    #[serde(default)]
    lstrip: bool,
    #[serde(default)]
    rstrip: bool,
    #[serde(default)]
    normalized: bool,
}

/// A token the tokenizer adds beside its model's vocabulary.
struct AddedToken {
    content: String,
    id: u32,
    special: bool,
}

/// Encodes rendered prompts so that only the chat template's own text reads
/// as an added token.
pub(crate) struct PromptTokenizer {
    /// The tokenizer as `tokenizer.json` describes it.
    full: Tokenizer,
    /// The same pipeline without its added tokens: how ordinary text encodes.
    plain: Tokenizer,
    /// The added tokens, the longest first, as the tokenizer finds them.
    added: Vec<AddedToken>,
    /// The first character of each added token.
    first_chars: Vec<char>,
    /// Whether a byte value is the first byte of an added token.
    first_bytes: [bool; 256],
    /// Whether the tokenizer finds its added tokens as their literal text
    /// alone, so an unmarked prompt may be encoded by it directly.
    literal: bool,
    /// The mark set after the first character of an added token that begins
    /// in client text: 128 random bits drawn at load, which no request holds.
    mark: String,
    options: EncodeOptions,
    vocabulary_size: u32,
}

impl PromptTokenizer {
    /// Builds the prompt tokenizer from the text of a `tokenizer.json`.
    pub(crate) fn load(json: &str) -> Result<Self, ChatError> {
        let document: TokenizerDocument =
            serde_json::from_str(json).map_err(|error| ChatError::ModelJson {
                file: TOKENIZER_FILE,
                reason: error.to_string(),
            })?;
        let mark = format!("__splash_quoted_{:016x}{:016x}__", random_u64(), random_u64());
        check_added_tokens(&document, &mark)?;
        let full = tokenizers::from_str(json).map_err(load_error)?;
        let plain = match top_level_value(json, "added_tokens") {
            Some(span) => {
                let without = format!("{}[]{}", &json[..span.start], &json[span.end..]);
                tokenizers::from_str(&without).map_err(load_error)?
            }
            None => full.clone(),
        };
        let literal = document.normalizer.is_none()
            || !document.added_tokens.iter().any(|token| token.normalized);
        let highest_added = document.added_tokens.iter().map(|token| token.id).max();
        let vocabulary_size = to_u32(full.get_vocab_size(true))
            .max(highest_added.map_or(0, |id| id.saturating_add(1)));
        let mut added: Vec<AddedToken> = document
            .added_tokens
            .into_iter()
            .map(|token| AddedToken {
                special: token.special
                    || (token.content.starts_with('<') && token.content.ends_with('>')),
                content: token.content,
                id: token.id,
            })
            .collect();
        added.sort_by_key(|token| std::cmp::Reverse(token.content.len()));
        let mut first_bytes = [false; 256];
        let mut first_chars = Vec::new();
        for token in &added {
            if let Some(first) = token.content.chars().next() {
                if !first_chars.contains(&first) {
                    first_chars.push(first);
                }
                first_bytes[usize::from(token.content.as_bytes()[0])] = true;
            }
        }
        Ok(Self {
            full,
            plain,
            added,
            first_chars,
            first_bytes,
            literal,
            mark,
            options: EncodeOptions::no_specials(),
            vocabulary_size,
        })
    }

    /// The tokenizer as `tokenizer.json` describes it.
    pub(crate) fn tokenizer(&self) -> &Tokenizer {
        &self.full
    }

    /// LLGuidance treats angle-bracketed additions as special even when
    /// their tokenizer metadata marks them as ordinary additions.
    pub(crate) fn special_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.added.iter().filter(|token| token.special).map(|token| token.id)
    }

    /// The tokenizer's highest token id plus one.
    pub(crate) fn vocabulary_size(&self) -> u32 {
        self.vocabulary_size
    }

    /// `text`, which a client sent, with the mark inside every added token it
    /// begins: one it spells whole, and one its end cuts off, which what the
    /// template writes next could complete. A U+0000 is U+FFFD first, as
    /// upstream makes it. The template renders the marked text as any other.
    pub(crate) fn quote(&self, text: &str) -> String {
        let text: Cow<'_, str> = if text.contains('\0') {
            Cow::Owned(text.replace('\0', "\u{FFFD}"))
        } else {
            Cow::Borrowed(text)
        };
        let mut quoted = String::with_capacity(text.len());
        for (index, character) in text.char_indices() {
            quoted.push(character);
            if self.first_chars.contains(&character) && self.begins_added_token(&text[index..]) {
                quoted.push_str(&self.mark);
            }
        }
        quoted
    }

    /// `text` without its marks: the text the model reads.
    pub(crate) fn unquoted(&self, text: &str) -> String {
        text.replace(self.mark.as_str(), "")
    }

    /// The tokens of `text`, a rendered prompt or a part of one that encodes on
    /// its own. Each added token it still spells whole is the template's, and
    /// the text between two of them, its marks taken out, encodes as ordinary
    /// text.
    pub(crate) fn tokens(&self, text: &str) -> Result<Vec<u32>, ChatError> {
        let mut ids = Vec::with_capacity(text.len() / 3);
        if self.literal && !text.contains(self.mark.as_str()) {
            encode_into(&self.full, &self.options, text, &mut ids)?;
            return Ok(ids);
        }
        let bytes = text.as_bytes();
        let mut at = 0;
        let mut plain_start = 0;
        while at < bytes.len() {
            let matched = if self.first_bytes[usize::from(bytes[at])] && text.is_char_boundary(at)
            {
                self.added_token_at(&text[at..])
            } else {
                None
            };
            match matched {
                Some(token) => {
                    self.encode_plain(&text[plain_start..at], &mut ids)?;
                    ids.push(token.id);
                    at += token.content.len();
                    plain_start = at;
                }
                None => at += 1,
            }
        }
        self.encode_plain(&text[plain_start..], &mut ids)?;
        Ok(ids)
    }

    /// Whether an added token begins at the start of `rest`: `rest` spells one
    /// whole, or ends inside one.
    fn begins_added_token(&self, rest: &str) -> bool {
        self.added.iter().any(|token| {
            rest.starts_with(token.content.as_str()) || token.content.starts_with(rest)
        })
    }

    /// The longest added token `rest` spells whole at its start.
    fn added_token_at(&self, rest: &str) -> Option<&AddedToken> {
        self.added
            .iter()
            .find(|token| rest.starts_with(token.content.as_str()))
    }

    /// Appends the tokens of `part`, text between two added tokens, encoded
    /// without its marks and with no added token recognised.
    fn encode_plain(&self, part: &str, ids: &mut Vec<u32>) -> Result<(), ChatError> {
        if part.is_empty() {
            return Ok(());
        }
        if part.contains(self.mark.as_str()) {
            encode_into(&self.plain, &self.options, &self.unquoted(part), ids)
        } else {
            encode_into(&self.plain, &self.options, part, ids)
        }
    }
}

/// Appends the ids `tokenizer` encodes `text` as.
fn encode_into(
    tokenizer: &Tokenizer,
    options: &EncodeOptions,
    text: &str,
    ids: &mut Vec<u32>,
) -> Result<(), ChatError> {
    let mut tokens: Vec<Token> = Vec::new();
    tokenizer
        .encode_into(text, options, &mut tokens)
        .map_err(|_| ChatError::Tokenize)?;
    ids.extend(tokens.iter().map(|token| token.id()));
    Ok(())
}

fn load_error(error: tokenizers::Error) -> ChatError {
    ChatError::TokenizerLoad {
        reason: error.to_string(),
    }
}

/// A count as a u32, saturating: no vocabulary or prompt reaches the limit.
pub(crate) fn to_u32(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Refuses a tokenizer whose added tokens cannot be kept out of client text,
/// by the rules of upstream's `tokenization.added_tokens`.
fn check_added_tokens(document: &TokenizerDocument, mark: &str) -> Result<(), ChatError> {
    for token in &document.added_tokens {
        if token.lstrip || token.rstrip || token.single_word {
            return Err(ChatError::TokenizerContract {
                reason: "an added token must be found as its literal text",
            });
        }
        if !quotable(&token.content, mark) {
            return Err(ChatError::TokenizerContract {
                reason: "an added token cannot be quoted",
            });
        }
    }
    if !document.added_tokens.is_empty() && !encodes_segments_alone(document) {
        return Err(ChatError::TokenizerContract {
            reason: "the text between two added tokens must encode on its own",
        });
    }
    Ok(())
}

/// Whether the mark can go after the first character of the added token
/// `text`: the token has two characters or more, and the mark's own text
/// completes no token with the characters around it.
fn quotable(text: &str, mark: &str) -> bool {
    if text.chars().count() < 2 || mark.contains(text) {
        return false;
    }
    !text
        .char_indices()
        .skip(1)
        .any(|(index, _)| mark.starts_with(&text[index..]) || mark.ends_with(&text[..index]))
}

/// Whether the text between two literal added tokens encodes as it does
/// alone: byte-level BPE without dropout after regex splits, and no normalizer
/// or NFC. Reads both the legacy `1.0` layout and the canonical `2.0` one.
fn encodes_segments_alone(document: &TokenizerDocument) -> bool {
    let model = &document.model;
    if model.kind.as_deref() != Some("BPE") || model.dropout.is_some_and(|rate| rate != 0.0) {
        return false;
    }
    let normalizer_fits = document
        .normalizer
        .as_ref()
        .is_none_or(|normalizer| component_type(normalizer) == Some("NFC"));
    if !normalizer_fits {
        return false;
    }
    if document.version.as_deref() == Some("2.0") {
        model.byte_level == Some(true)
            && document.piece_normalizer.is_none()
            && document
                .pre_tokenizer
                .as_ref()
                .is_none_or(|pre| components(pre).iter().all(|part| is_type(part, "Split")))
    } else {
        document.pre_tokenizer.as_ref().is_some_and(legacy_splits)
    }
}

/// Whether a legacy pre-tokenizer is regex splits followed by one `ByteLevel`
/// that adds no prefix space.
fn legacy_splits(pre_tokenizer: &Value) -> bool {
    let parts = components(pre_tokenizer);
    let Some((last, splits)) = parts.split_last() else {
        return false;
    };
    let adds_prefix_space = last
        .get("add_prefix_space")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    splits.iter().all(|part| is_type(part, "Split"))
        && is_type(last, "ByteLevel")
        && !adds_prefix_space
}

/// A pre-tokenizer's members: those of a `Sequence`, or the component itself.
fn components(pre_tokenizer: &Value) -> Vec<&Value> {
    if component_type(pre_tokenizer) == Some("Sequence") {
        pre_tokenizer
            .get("pretokenizers")
            .and_then(Value::as_array)
            .map(|parts| parts.iter().collect())
            .unwrap_or_default()
    } else {
        vec![pre_tokenizer]
    }
}

fn component_type(component: &Value) -> Option<&str> {
    component.get("type").and_then(Value::as_str)
}

fn is_type(component: &Value, name: &str) -> bool {
    component_type(component) == Some(name)
}
