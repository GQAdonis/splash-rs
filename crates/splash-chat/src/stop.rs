//! Match requested stops before channel projection. Retain token boundaries
//! so a stop beginning inside a native delimiter cannot expose half a tag.

use std::borrow::Cow;
use std::collections::VecDeque;

/// A static string denotes a native control token. Ordinary decoded text
/// stays owned even when it happens to spell the same tag.
pub(crate) struct Piece {
    pub(crate) position: u32,
    pub(crate) text: Cow<'static, str>,
}

struct Pattern {
    bytes: Vec<u8>,
    failure: Vec<usize>,
    matched: usize,
}

impl Pattern {
    fn new(stop: &str) -> Self {
        let mut pattern = Self {
            bytes: stop.as_bytes().to_vec(),
            failure: Vec::with_capacity(stop.len()),
            matched: 0,
        };
        pattern.failure.push(0);
        for byte in stop.bytes().skip(1) {
            pattern.advance(byte);
            pattern.failure.push(pattern.matched);
        }
        pattern.matched = 0;
        pattern
    }

    fn advance(&mut self, byte: u8) {
        while self.matched != 0 && self.bytes.get(self.matched) != Some(&byte) {
            self.matched = self.failure.get(self.matched - 1).copied().unwrap_or(0);
        }
        if self.bytes.get(self.matched) == Some(&byte) {
            self.matched += 1;
        }
    }

    /// Number of bytes to withhold from the end of the accumulated stream.
    fn search(&mut self, text: &str) -> Option<usize> {
        for (offset, byte) in text.bytes().enumerate() {
            self.advance(byte);
            if self.matched == self.bytes.len() {
                return Some(text.len() - offset - 1 + self.matched);
            }
        }
        None
    }
}

pub(crate) struct StopMatcher {
    patterns: Vec<Pattern>,
    held: VecDeque<Piece>,
    bytes: usize,
    pub(crate) matched: bool,
}

impl StopMatcher {
    pub(crate) fn new(stops: &[String]) -> Self {
        Self {
            patterns: stops.iter().map(|stop| Pattern::new(stop)).collect(),
            held: VecDeque::new(),
            bytes: 0,
            matched: false,
        }
    }

    pub(crate) fn push<E>(
        &mut self,
        piece: Piece,
        mut send: impl FnMut(Piece) -> Result<(), E>,
    ) -> Result<(), E> {
        if self.matched || piece.text.is_empty() {
            return Ok(());
        }
        if self.patterns.is_empty() {
            return send(piece);
        }
        let stop = self.patterns.iter_mut().filter_map(|p| p.search(&piece.text)).max();
        self.matched = stop.is_some();
        let held = stop.unwrap_or_else(|| {
            self.patterns.iter().map(|p| p.matched).max().unwrap_or(0)
        });
        self.bytes += piece.text.len();
        self.held.push_back(piece);
        let ready = self.bytes.saturating_sub(held);
        let mut remaining = ready;
        while let Some(front) = self.held.front() {
            if front.text.len() > remaining {
                if self.matched && remaining != 0
                    && let Cow::Owned(text) = &front.text
                    && let Some(prefix) = text.get(..remaining)
                {
                    send(Piece { position: front.position, text: Cow::Owned(prefix.to_owned()) })?;
                }
                break;
            }
            if let Some(part) = self.held.pop_front() {
                remaining -= part.text.len();
                self.bytes -= part.text.len();
                send(part)?;
            }
        }
        if self.matched {
            self.held.clear();
            self.bytes = 0;
        }
        Ok(())
    }

    pub(crate) fn finish(self) -> impl Iterator<Item = Piece> {
        self.held.into_iter()
    }
}
