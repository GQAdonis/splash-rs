//! Adapter for Splash's byte-level Qwen BPE. A token can be half of a
//! Unicode scalar, so the trie must never be built from decoded strings.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use llguidance::toktrie::{TokEnv, TokRxInfo, TokTrie, TokenizerEnv};
use tokenizers::pipeline::Model;
use tokenizers::{EncodeOptions, Tokenizer};

use crate::prompt_tokenizer::PromptTokenizer;
use crate::ChatError;

// TokenizerEnv callbacks cannot return a Result. A callback failure invalidates
// the enclosing synchronous operation on this thread, never another request.
thread_local! {
    static ENCODE_ERROR: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn checked<T>(operation: impl FnOnce() -> T) -> Result<T, ChatError> {
    let previous = ENCODE_ERROR.replace(false);
    let result = operation();
    if ENCODE_ERROR.replace(previous) {
        Err(ChatError::Tokenize)
    } else {
        Ok(result)
    }
}

fn invalid() -> ChatError {
    ChatError::TokenizerContract {
        reason: "the byte vocabulary cannot represent Qwen output constraints",
    }
}

struct Environment {
    trie: TokTrie,
    encoder: Tokenizer,
    options: EncodeOptions,
}

impl Environment {
    fn encode(&self, text: &str) -> Vec<u32> {
        let mut tokens = Vec::new();
        if self.encoder.encode_into(text, &self.options, &mut tokens).is_err() {
            ENCODE_ERROR.set(true);
            // Keep the trie traversal well formed until checked discards it.
            return self.trie.greedy_tokenize(text.as_bytes());
        }
        tokens.iter().map(|token| token.id()).collect()
    }
}

impl TokenizerEnv for Environment {
    fn tok_trie(&self) -> &TokTrie {
        &self.trie
    }

    fn tokenize_bytes(&self, bytes: &[u8]) -> Vec<u32> {
        self.trie.tokenize_with_greedy_fallback(bytes, |text| self.encode(text))
    }

    fn tokenize_bytes_special(&self, bytes: &[u8]) -> Vec<u32> {
        self.trie.tokenize_with_greedy_fallback(bytes, |text| {
            self.trie.tokenize_with_special(text, |part| self.encode(part))
        })
    }
}

// Tokenizer::id_to_token spells each byte-level BPE entry using the
// printable GPT byte alphabet. Invert that spelling without UTF-8 loss.
fn alphabet() -> HashMap<char, u8> {
    let mut next = 256;
    (0..=u8::MAX).filter_map(|byte| {
        let spelling = match byte {
            b'!'..=b'~' | 0xa1..=0xac | 0xae..=0xff => char::from(byte),
            _ => {
                let ch = char::from_u32(next)?;
                next += 1;
                ch
            }
        };
        Some((spelling, byte))
    }).collect()
}

fn special(text: &str) -> Vec<u8> {
    std::iter::once(TokTrie::SPECIAL_TOKEN_MARKER).chain(text.bytes()).collect()
}

pub(super) fn environment(
    prompt: &PromptTokenizer,
    vocabulary: u32,
    stops: &[u32],
) -> Result<TokEnv, ChatError> {
    let encoder = prompt.tokenizer();
    let Some(&eos) = stops.first() else {
        return Err(invalid());
    };
    // A toktrie node has 24 bits for an id, with the highest reserved.
    if vocabulary > 0x00ff_ffff || stops.iter().any(|&id| id >= vocabulary)
        || !matches!(encoder.get_model(), Model::BPE(bpe) if bpe.is_byte_level())
    {
        return Err(invalid());
    }
    let alphabet = alphabet();
    let specials: HashSet<_> = prompt.special_ids().collect();
    let mut words = Vec::with_capacity(vocabulary as usize);
    let mut singles = HashSet::new();
    let mut size = 1usize;
    for id in 0..vocabulary {
        let word = if let Some(text) = encoder.id_to_token(id) {
            if specials.contains(&id) {
                special(&text)
            } else {
                text.chars().map(|ch| alphabet.get(&ch).copied())
                    .collect::<Option<Vec<_>>>().ok_or_else(invalid)?
            }
        } else if id >= prompt.vocabulary_size() {
            // Ready may include model padding above the tokenizer. Its ids
            // have no text and must not be available to ordinary lexemes.
            special(&format!("<[{id}]>"))
        } else {
            Vec::new()
        };
        if let [byte] = word.as_slice() {
            singles.insert(*byte);
        }
        // Trie links encode 10 bits of ascent and 22 bits of subtree size.
        size = size.checked_add(word.len()).ok_or_else(invalid)?;
        if word.len() >= 1024 || size >= 1 << 22 {
            return Err(invalid());
        }
        words.push(word);
    }
    if singles.len() != 256 || encoder.get_vocab(true).any(|(_, id)| id >= vocabulary) {
        return Err(invalid());
    }
    let trie = TokTrie::from(&TokRxInfo::new(vocabulary, eos), &words).with_eos_tokens(stops);
    for tag in ["<tool_call>", "</tool_call>", "</think>", "<|im_end|>", "<|endoftext|>"] {
        if trie.get_special_token(tag).is_none_or(|id| encoder.token_to_id(tag) != Some(id)) {
            return Err(invalid());
        }
    }
    let options = EncodeOptions::no_specials().without_padding().without_truncation();
    Ok(Arc::new(Environment { trie, encoder: encoder.clone(), options }))
}
