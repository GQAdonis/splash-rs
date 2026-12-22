//! Streamed token ids to text.
//!
//! Follows upstream's `CallbackStreamer` (`server/backend.py`), which drives
//! the tokenizer library's `DecodeStream` with special tokens skipped and, at
//! the end, emits what is left without a trailing U+FFFD. The library's stream
//! has no such flush and words its one error with decoded text, so its
//! algorithm is carried here: decode the window of pending ids, hold the
//! result back while it ends in U+FFFD (a character still missing bytes), and
//! otherwise return what it adds to the text already returned.

use std::fmt;

use tokenizers::{DecodeOptions, Tokenizer};

use crate::error::ChatError;

const INCOMPLETE: char = '\u{FFFD}';

/// Decodes one request's output tokens as they arrive. Make one per request
/// with [`crate::ModelFiles::stream_decoder`].
pub struct StreamDecoder {
    tokenizer: Tokenizer,
    options: DecodeOptions,
    /// The ids whose text is not settled yet, after those kept as context.
    ids: Vec<u32>,
    /// The text of the context ids: what a decode of `ids` must start with.
    prefix: String,
    /// How many of `ids` were context when `prefix` was decoded.
    prefix_index: usize,
}

impl StreamDecoder {
    pub(crate) fn new(tokenizer: Tokenizer) -> Self {
        Self {
            tokenizer,
            options: DecodeOptions::default(),
            ids: Vec::new(),
            prefix: String::new(),
            prefix_index: 0,
        }
    }

    /// Takes the next output tokens and returns the text they complete: empty
    /// while the last character is still missing bytes. Special tokens add no
    /// text.
    pub fn push(&mut self, ids: &[u32]) -> Result<String, ChatError> {
        if ids.is_empty() {
            return Ok(String::new());
        }
        self.ids.extend_from_slice(ids);
        let decoded = self.decode()?;
        if decoded.len() <= self.prefix.len() || decoded.ends_with(INCOMPLETE) {
            return Ok(String::new());
        }
        let text = decoded
            .strip_prefix(self.prefix.as_str())
            .ok_or(ChatError::DecodeDiverged)?
            .to_owned();
        self.ids.drain(..self.prefix_index);
        self.prefix = self.decode()?;
        self.prefix_index = self.ids.len();
        Ok(text)
    }

    /// Ends the stream and returns the text still held back, without the
    /// U+FFFD of a character the output never finished. Empty where the held
    /// tokens cannot be decoded: every earlier `push` reported that already.
    #[must_use]
    pub fn finish(self) -> String {
        let Ok(decoded) = self.decode() else {
            return String::new();
        };
        decoded
            .strip_prefix(self.prefix.as_str())
            .unwrap_or_default()
            .trim_end_matches(INCOMPLETE)
            .to_owned()
    }

    /// A native control token starts a new decode run. Flush the old run
    /// with the tokenizer's replacement for an unfinished character, as
    /// opposed to trimming such a character at the logical end of output.
    pub(crate) fn end_run(&mut self) -> Result<String, ChatError> {
        let pending = self
            .decode()?
            .strip_prefix(self.prefix.as_str())
            .ok_or(ChatError::DecodeDiverged)?
            .to_owned();
        self.ids.clear();
        self.prefix.clear();
        self.prefix_index = 0;
        Ok(pending)
    }

    fn decode(&self) -> Result<String, ChatError> {
        self.tokenizer
            .decode(&self.ids, &self.options)
            .map_err(|_| ChatError::Decode)
    }
}

/// Shows how many tokens are pending, never the tokens or their text.
impl fmt::Debug for StreamDecoder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StreamDecoder")
            .field("pending_tokens", &self.ids.len())
            .field("returned_prefix_bytes", &self.prefix.len())
            .finish()
    }
}
