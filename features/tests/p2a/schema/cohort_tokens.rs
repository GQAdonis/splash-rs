//! Independent Qwen4 byte lookup. Use the authenticated snapshot directly,
//! never the production tokenizer, projector or decoded segment callbacks.
use std::collections::HashMap;

use serde::Deserialize;
use splash_features::fixtures::model_dir;

use super::super::fixtures::{hex, read};
use super::{Fault, Result};

const TABLE: Fault = Fault::Blocked("missing pinned Qwen4 byte vocabulary");
const TOKEN: Fault = Fault::Fail("unmapped committed token");
// Pinned tokenizer/index.json and runtime/model/Qwen4Exp.hpp.
const DIGEST: &str = "acfb8b5f1aefe5b6705cb33f4bd82e0525efcd6c26658f26a15397696983262e";
const STOPS: [u32; 2] = [248044, 248046];

#[derive(Deserialize)]
struct Document {
    model: Model,
    added_tokens: Vec<Added>,
}

#[derive(Deserialize)]
struct Model {
    vocab: HashMap<String, u32>,
}

#[derive(Deserialize)]
struct Added {
    id: u32,
    content: String,
}

pub(in super::super) struct TokenTable {
    ordinary: HashMap<u32, Vec<u8>>,
    added: HashMap<u32, Vec<u8>>,
}

impl TokenTable {
    pub(in super::super) async fn load() -> Result<Self> {
        tokio::task::spawn_blocking(Self::from_snapshot).await.map_err(|_| TABLE)?
    }

    fn from_snapshot() -> Result<Self> {
        let path = model_dir().join("tokenizer/tokenizer.json").canonicalize().map_err(|_| TABLE)?;
        let bytes = read(&path, 64 << 20)?;
        if hex(&bytes) != DIGEST {
            return Err(TABLE);
        }
        let document: Document = serde_json::from_slice(&bytes).map_err(|_| TABLE)?;
        // The byte alphabet maps control characters and gaps in printable
        // Latin-1 to consecutive Unicode code points starting at U+0100.
        let escaped = (0..=32).chain(127..=160).chain([173]).collect::<Vec<u8>>();
        let decode = |ch: char| match ch as u32 {
            33..=126 | 161..=172 | 174..=255 => Ok(ch as u8),
            code => code.checked_sub(256).and_then(|i| escaped.get(i as usize)).copied().ok_or(TABLE),
        };
        let mut ordinary = HashMap::with_capacity(document.model.vocab.len());
        for (word, id) in document.model.vocab {
            let bytes = word.chars().map(decode).collect::<Result<Vec<_>>>()?;
            if ordinary.insert(id, bytes).is_some() {
                return Err(TABLE);
            }
        }
        let mut added = HashMap::new();
        for entry in document.added_tokens {
            ordinary.remove(&entry.id);
            if added.insert(entry.id, entry.content.into_bytes()).is_some() {
                return Err(TABLE);
            }
        }
        Ok(Self { ordinary, added })
    }

    pub(super) fn entries(&self) -> impl Iterator<Item = (u32, &[u8])> {
        self.ordinary.iter().map(|(&id, bytes)| (id, bytes.as_slice()))
    }

    pub(in super::super) fn raw(&self, ids: &[u32]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        for id in ids {
            let word = self.ordinary.get(id).or_else(|| self.added.get(id)).ok_or(TOKEN)?;
            bytes.extend_from_slice(word);
        }
        Ok(bytes)
    }

    pub(super) fn visible(&self, ids: &[u32]) -> Result<Vec<u8>> {
        // Thinking is already closed by this prompt. Only a terminal model
        // stop may be removed. Keep all whitespace and internal markers.
        match ids.split_last() {
            Some((last, prefix)) if STOPS.contains(last) => self.raw(prefix),
            _ => self.raw(ids),
        }
    }
}
