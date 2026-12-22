//! Synchronous LLGuidance adapter. The host owns the bounded preparation,
//! mask and finalization workers. No engine, wire or runtime types enter here.

mod tokenizer;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use llguidance::{Matcher, ParserFactory};

use crate::schema::{invalid_response, invalid_tool};
use crate::{ChatError, GenerationEnd, ModelFiles, PreparedConversation};

/// A single mask calculation, borrowing the engine's immutable input.
pub struct MaskInput<'a> {
    /// Native commits since the preceding calculation.
    pub committed: &'a [u32],
    /// Each proposal leads to the next numbered row, starting with row one.
    pub simulation_tokens: &'a [u32],
    /// Parent proposal indices. The first entry is u32::MAX.
    pub parents: &'a [u32],
    /// Packed words per row, including any padding in the last word.
    pub words_per_mask: usize,
    /// Per-row forced-token capacity of this verification window.
    pub max_forced: usize,
    /// Cancellation, deadline expiry or loss of the native generation.
    pub cancelled: &'a AtomicBool,
}

/// The committed row followed by one row per proposal, in input order.
pub struct MaskRows {
    /// Least significant bit first. No row is empty.
    pub words: Vec<u32>,
    /// One capped run per row. A verification anchor ignores row zero.
    pub forced: Vec<Vec<u32>>,
    /// Counts before applying the row capacity, for in-memory observation.
    pub forced_lengths: Vec<usize>,
}

/// Immutable grammar compiler for one model and engine geometry.
pub struct ConstraintFactory {
    factory: ParserFactory,
    geometry: Geometry,
}

#[derive(Clone)]
struct Geometry {
    vocabulary: u32,
    max_forced: usize,
    stops: Vec<u32>,
}

impl ModelFiles {
    /// Build once per engine geometry on a blocking worker. The model's
    /// tokenizer, including added tokens, supplies canonical forced runs.
    ///
    /// # Errors
    /// Rejects an incompatible Ready profile or byte vocabulary.
    pub fn constraint_factory(
        &self,
        vocabulary_size: u32,
        stop_tokens: &[u32],
        mask_rows: u32,
    ) -> Result<ConstraintFactory, ChatError> {
        self.check_against_engine(vocabulary_size, stop_tokens)?;
        if mask_rows == 0 || self.thinking_generation().is_none() {
            return Err(ChatError::TokenizerContract {
                reason: "constraints need a supported Qwen format and a nonempty mask window",
            });
        }
        // Qwen's stop texts are ordered end-of-text, then end-of-turn.
        let mut stops = stop_tokens.to_vec();
        stops.sort_unstable();
        let environment = tokenizer::environment(self.prompt_tokenizer(), vocabulary_size, &stops)?;
        // In LLGuidance 1.8.0 the default slices are its JSON slices, and
        // the default inference capabilities disable backtracking.
        let mut factory = tokenizer::checked(|| ParserFactory::new_simple(&environment))?
            .map_err(|_| ChatError::TokenizerContract {
                reason: "the vocabulary cannot supply grammar masks",
            })?;
        factory.quiet();
        factory.limits_mut().verbose_errors = false;
        Ok(ConstraintFactory {
            factory,
            geometry: Geometry {
                vocabulary: vocabulary_size,
                max_forced: (mask_rows - 1) as usize,
                stops,
            },
        })
    }
}

impl ConstraintFactory {
    /// Start a private, forward-only matcher before dispatch. The mask
    /// provider owns the first handle, the output consumer keeps the second.
    ///
    /// # Errors
    /// Rejects a grammar incompatible with the actual token table, including
    /// a strict call whose opening exceeds the parser's complexity limit.
    pub fn start(
        &self,
        prepared: &PreparedConversation,
    ) -> Result<Option<(ConstraintMatcher, ConstraintTail)>, ChatError> {
        self.start_cancellable(prepared, &AtomicBool::new(false))
    }

    /// As in [`Self::start`], with cancellation checks between compilation
    /// and each parser prefix. A single LLGuidance operation is synchronous.
    ///
    /// # Errors
    /// Also rejects cancelled preparation, without issuing a matcher.
    pub fn start_cancellable(
        &self,
        prepared: &PreparedConversation,
        cancelled: &AtomicBool,
    ) -> Result<Option<(ConstraintMatcher, ConstraintTail)>, ChatError> {
        live(cancelled)?;
        let Some(grammar) = &prepared.constraints.grammar else {
            return Ok(None);
        };
        let matcher = tokenizer::checked(|| {
            Matcher::new(self.factory.create_parser(grammar.clone()))
        })?;
        live(cancelled)?;
        if matcher.is_error() {
            return Err(if prepared.constraints.structured() {
                invalid_response()
            } else {
                invalid_tool()
            });
        }
        let environment = self.factory.tok_env();
        for tool in prepared.policy.allowed().filter(|tool| tool.strict()) {
            let opening = format!("<tool_call>\n<function={}>\n", tool.name());
            let mut prefix = Vec::new();
            if prepared.thinking {
                prefix.push(248069);
            }
            prefix.extend(tokenizer::checked(|| environment.tokenize(&opening))?);
            let mut branch = matcher.deep_clone();
            tokenizer::checked(|| branch.consume_tokens(&prefix))?.map_err(|_| invalid_tool())?;
            live(cancelled)?;
        }
        let state = Arc::new(Mutex::new(Some(State {
            matcher,
            geometry: self.geometry.clone(),
            history: Vec::new(),
            eos: false,
        })));
        Ok(Some((ConstraintMatcher(Arc::clone(&state)), ConstraintTail(state))))
    }
}

// The engine can drop its provider before the last commits are checked.
// A failed computation takes the state permanently. An interrupted request
// cannot accidentally reuse a partially advanced parser.
type Shared = Arc<Mutex<Option<State>>>;

/// The provider half of a request. Move this handle to a blocking worker.
pub struct ConstraintMatcher(Shared);

/// The finalization half. Consuming this handle closes the matcher.
pub struct ConstraintTail(Shared);

struct State {
    matcher: Matcher,
    geometry: Geometry,
    history: Vec<u32>,
    eos: bool,
}

fn live(cancelled: &AtomicBool) -> Result<(), ChatError> {
    if cancelled.load(Ordering::Acquire) {
        Err(ChatError::ConstraintFailed)
    } else {
        Ok(())
    }
}

impl ConstraintMatcher {
    /// Advance only by commits, then evaluate proposals without rollback.
    /// The engine enforces its deadline and sets cancellation on expiry.
    ///
    /// # Errors
    /// Rejects cancelled, stale or malformed work and unusable parser rows.
    pub fn compute(&mut self, input: MaskInput<'_>) -> Result<MaskRows, ChatError> {
        live(input.cancelled)?;
        let mut slot = self.0.try_lock().map_err(|_| ChatError::ConstraintFailed)?;
        let mut state = slot.take().ok_or(ChatError::ConstraintFailed)?;
        let rows = tokenizer::checked(|| state.compute(input))??;
        *slot = Some(state);
        Ok(rows)
    }
}

impl ConstraintTail {
    /// On a blocking worker, account for commits after the last mask and
    /// require acceptance for a natural end. A length cutoff may leave the
    /// grammar open. Drop the handle on cancellation or a matched stop.
    ///
    /// # Errors
    /// Rejects a changed commit history, invalid suffix or false natural end.
    pub fn finish(
        self,
        all_tokens: &[u32],
        end: GenerationEnd,
        cancelled: &AtomicBool,
    ) -> Result<(), ChatError> {
        if end == GenerationEnd::Stopped {
            return Ok(());
        }
        live(cancelled)?;
        let mut state = self.0.try_lock().map_err(|_| ChatError::ConstraintFailed)?
            .take().ok_or(ChatError::ConstraintFailed)?;
        let remaining = all_tokens.strip_prefix(state.history.as_slice())
            .ok_or(ChatError::ConstraintFailed)?;
        tokenizer::checked(|| {
            state.consume(remaining, cancelled)?;
            if end == GenerationEnd::Natural
                && !state.matcher.is_accepting().map_err(|_| ChatError::ConstraintFailed)?
            {
                return Err(ChatError::ConstraintFailed);
            }
            live(cancelled)
        })?
    }
}

impl State {
    fn consume(&mut self, tokens: &[u32], cancelled: &AtomicBool) -> Result<(), ChatError> {
        for &token in tokens {
            live(cancelled)?;
            if self.eos || token >= self.geometry.vocabulary {
                return Err(ChatError::ConstraintFailed);
            }
            let eos = self.geometry.stops.contains(&token);
            // After NoExtension the API rejects another consume, although
            // the engine still receives the EOS-only mask and emits a stop.
            if self.matcher.is_stopped() {
                if !eos || self.matcher.is_error()
                    || !self.matcher.is_accepting().map_err(|_| ChatError::ConstraintFailed)?
                {
                    return Err(ChatError::ConstraintFailed);
                }
            } else {
                self.matcher.consume_token(token).map_err(|_| ChatError::ConstraintFailed)?;
            }
            self.eos = eos;
        }
        self.history.extend_from_slice(tokens);
        live(cancelled)
    }

    fn compute(&mut self, input: MaskInput<'_>) -> Result<MaskRows, ChatError> {
        let proposals = input.simulation_tokens;
        let width = self.geometry.vocabulary.div_ceil(32) as usize;
        if input.words_per_mask != width || input.max_forced > self.geometry.max_forced
            || proposals.len() > input.max_forced || proposals.len() != input.parents.len()
        {
            return Err(ChatError::ConstraintFailed);
        }
        let parents = parents(input.parents)?;
        self.consume(input.committed, input.cancelled)?;
        if self.eos {
            return Err(ChatError::ConstraintFailed);
        }
        let count = proposals.len() + 1;
        let mut rows = MaskRows {
            words: Vec::with_capacity(count.checked_mul(width).ok_or(ChatError::ConstraintFailed)?),
            forced: Vec::with_capacity(count),
            forced_lengths: Vec::with_capacity(count),
        };
        rows.reach(&mut self.matcher, &self.geometry, &input, proposals.is_empty())?;
        if proposals.is_empty() {
            return Ok(rows);
        }
        // The root remains persistent. Store only branches with children.
        // Move each parent to its last child, deep-copy it for every sibling.
        let mut remaining = vec![0usize; count];
        for &parent in &parents {
            *remaining.get_mut(parent).ok_or(ChatError::ConstraintFailed)? += 1;
        }
        let mut branches = Vec::with_capacity(count);
        branches.push(Some(self.matcher.deep_clone()));
        for (index, (&token, &parent)) in proposals.iter().zip(&parents).enumerate() {
            live(input.cancelled)?;
            let pending = remaining.get_mut(parent).ok_or(ChatError::ConstraintFailed)?;
            *pending -= 1;
            let source = branches.get_mut(parent).ok_or(ChatError::ConstraintFailed)?;
            let mut child = if token >= self.geometry.vocabulary
                || self.geometry.stops.contains(&token)
            {
                None
            } else if *pending == 0 {
                source.take()
            } else {
                source.as_ref().map(Matcher::deep_clone)
            };
            if let Some(branch) = &mut child {
                live(input.cancelled)?;
                let accepted = branch.try_consume_tokens(&[token])
                    .map_err(|_| ChatError::ConstraintFailed)?;
                if accepted != 1 {
                    child = None;
                }
            }
            if let Some(branch) = &mut child {
                rows.reach(branch, &self.geometry, &input, true)?;
            } else {
                rows.inherit(parent, width)?;
            }
            if remaining.get(index + 1) == Some(&0) {
                child = None;
            }
            branches.push(child);
        }
        live(input.cancelled)?;
        Ok(rows)
    }
}

fn parents(indices: &[u32]) -> Result<Vec<usize>, ChatError> {
    indices.iter().enumerate().map(|(index, &parent)| {
        if index == 0 && parent == u32::MAX {
            Ok(0)
        } else if (parent as usize) < index {
            Ok(parent as usize + 1)
        } else {
            Err(ChatError::ConstraintFailed)
        }
    }).collect()
}

impl MaskRows {
    fn reach(
        &mut self,
        matcher: &mut Matcher,
        geometry: &Geometry,
        input: &MaskInput<'_>,
        force: bool,
    ) -> Result<(), ChatError> {
        live(input.cancelled)?;
        let mask = matcher.compute_mask_or_eos().map_err(|_| ChatError::ConstraintFailed)?;
        live(input.cancelled)?;
        // SimpleVob may reserve a sentinel word above a 32-aligned vocab.
        let row = mask.as_slice().get(..input.words_per_mask).ok_or(ChatError::ConstraintFailed)?;
        let (last, head) = row.split_last().ok_or(ChatError::ConstraintFailed)?;
        let usable = u32::MAX >> ((32 - geometry.vocabulary % 32) % 32);
        if last & usable == 0 && head.iter().all(|&word| word == 0) {
            return Err(ChatError::ConstraintFailed);
        }
        self.words.extend_from_slice(head);
        self.words.push(last & usable);
        let mut tokens = if force && !matcher.is_stopped() {
            matcher.compute_ff_tokens()
        } else {
            Vec::new()
        };
        live(input.cancelled)?;
        if matcher.is_error() || tokens.iter().any(|&token| token >= geometry.vocabulary) {
            return Err(ChatError::ConstraintFailed);
        }
        self.forced_lengths.push(tokens.len());
        tokens.truncate(input.max_forced);
        self.forced.push(tokens);
        Ok(())
    }

    fn inherit(&mut self, parent: usize, width: usize) -> Result<(), ChatError> {
        let start = parent.checked_mul(width).ok_or(ChatError::ConstraintFailed)?;
        let end = start.checked_add(width).ok_or(ChatError::ConstraintFailed)?;
        if end > self.words.len() {
            return Err(ChatError::ConstraintFailed);
        }
        self.words.extend_from_within(start..end);
        self.forced.push(Vec::new());
        self.forced_lengths.push(0);
        Ok(())
    }
}
