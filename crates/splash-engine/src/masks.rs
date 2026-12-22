//! A request owns one matcher. It moves to a blocking worker only while the
//! engine waits for a mask, then returns to that same request. Native Tokens
//! frames alone populate the next batch of commits.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use splash_protocol::limits::MAX_SIMULATION_TOKENS;
use splash_protocol::{MaskRequestEvent, MaskResponse};
use tokio::task::{AbortHandle, JoinError, JoinSet};
use tokio::time::Instant;

use crate::budgets::MASK_WAIT;
use crate::error::EngineError;
use crate::request::Retention;

/// Request-local matcher. Calls are serialized on the blocking pool.
/// Implementations must poll cancellation between bounded steps, including
/// when advancing committed state. Dropping a request can race an active call.
pub trait MaskProvider: Send + 'static {
    /// Consume the new commits once, then explore proposals on independent
    /// forward copies. Never advance persistent state with simulation tokens.
    ///
    /// # Errors
    ///
    /// Return a content-free error on cancellation or invalid matcher state.
    fn compute(&mut self, input: MaskInput<'_>) -> Result<MaskRows, MaskError>;
}

/// Inputs for one call. Token slices are private and must never be logged.
pub struct MaskInput<'a> {
    /// Native output since the previous mask. Empty before generation.
    pub committed: &'a [u32],
    /// Proposed tokens. Token i leads to row i + 1.
    pub simulation_tokens: &'a [u32],
    /// Parent token indices in topological order. The anchor uses u32::MAX.
    pub parents: &'a [u32],
    /// Packed u32 words per vocabulary row.
    pub words_per_mask: usize,
    /// Maximum number of forced tokens after any row.
    pub max_forced: usize,
    /// Set on stop, cancellation, expiry, terminal event or engine loss.
    pub cancelled: &'a AtomicBool,
}

/// The committed row followed by one row per simulation token. Rejected
/// branches inherit the parent's mask and have an empty forced run.
pub struct MaskRows {
    /// Packed rows in order, least significant bit first.
    pub words: Vec<u32>,
    /// One run per row. The engine ignores row zero during verification.
    pub forced: Vec<Vec<u32>>,
}

/// A provider could not produce usable masks. Matcher diagnostics can include
/// generated text, so the error carries no details.
#[derive(Debug, thiserror::Error)]
#[error("could not compute a token mask")]
pub struct MaskError;

#[derive(Clone, Copy)]
pub(crate) struct Geometry {
    pub(crate) vocabulary: u32,
    pub(crate) rows: u32,
}

impl Geometry {
    fn width(self) -> usize {
        self.vocabulary.div_ceil(32) as usize
    }

    fn max_forced(self) -> usize {
        self.rows.saturating_sub(1).min(MAX_SIMULATION_TOKENS) as usize
    }

    fn encode(self, request: &MaskRequestEvent, masks: MaskRows) -> Result<Vec<u8>, MaskError> {
        let rows = request.simulation_tokens.len() + 1;
        let width = self.width();
        if width == 0 || masks.words.len() != rows * width || masks.forced.len() != rows {
            return Err(MaskError);
        }
        // Padding bits beyond the vocabulary cannot make a row usable.
        let last_bits = self.vocabulary % 32;
        let valid = u32::MAX >> ((32 - last_bits) % 32);
        for row in masks.words.chunks_exact(width) {
            let (last, head) = row.split_last().ok_or(MaskError)?;
            if *last & valid == 0 && head.iter().all(|&word| word == 0) {
                return Err(MaskError);
            }
        }
        if let Some(&anchor) = request.simulation_tokens.first()
            && (anchor >= self.vocabulary
                || masks.words.get((anchor / 32) as usize).is_none_or(|word| {
                    *word & (1 << (anchor % 32)) == 0
                }))
        {
            return Err(MaskError);
        }
        let mut forced = Vec::new();
        for (row, tokens) in masks.forced.into_iter().enumerate() {
            if row == 0 && rows > 1 {
                continue;
            }
            // Bound each row independently, even if the matcher returned a
            // longer deterministic prefix than the native verify window.
            for token in tokens.into_iter().take(self.max_forced()) {
                if token >= self.vocabulary {
                    return Err(MaskError);
                }
                forced.push((row as u32, token));
            }
        }
        MaskResponse {
            request_id: request.request_id,
            mask_request_id: request.mask_request_id,
            words: masks.words,
            forced,
        }
        .encode()
        .map_err(|_| MaskError)
    }
}

/// Remains live through queueing and the last byte of the write.
pub(crate) struct Delivery {
    pub(crate) deadline: Instant,
    cancelled: Arc<AtomicBool>,
    written: AtomicBool,
}

impl Delivery {
    pub(crate) fn stale(&self) -> bool {
        self.cancelled.load(Ordering::Acquire) || Instant::now() >= self.deadline
    }

    pub(crate) fn written(&self) {
        self.written.store(true, Ordering::Release);
    }
}

struct Pending {
    id: u64,
    task: Option<AbortHandle>,
    delivery: Arc<Delivery>,
}

pub(crate) struct Answer {
    pub(crate) request_id: u64,
    mask_request_id: u64,
    frame: Result<Vec<u8>, MaskError>,
    state: WorkerState,
}

/// Move as a unit through the blocking queue, computation and join result.
/// Cancellation can remove the route before any of those owners finishes.
struct WorkerState {
    provider: Box<dyn MaskProvider>,
    commits: Vec<u32>,
    _retention: Retention,
}

pub(crate) struct Reply {
    pub(crate) bytes: Vec<u8>,
    pub(crate) delivery: Arc<Delivery>,
}

/// The provider is absent only while computing or after cancellation.
pub(crate) struct Masks {
    provider: Option<Box<dyn MaskProvider>>,
    commits: Vec<u32>,
    pending: Option<Pending>,
    pub(crate) cancelled: Arc<AtomicBool>,
}

impl Masks {
    pub(crate) fn new(provider: Box<dyn MaskProvider>) -> Self {
        Self {
            provider: Some(provider),
            commits: Vec::new(),
            pending: None,
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    pub(crate) fn commit(&mut self, tokens: &[u32]) {
        if !self.cancelled.load(Ordering::Acquire) {
            self.commits.extend_from_slice(tokens);
        }
    }

    pub(crate) fn deadline(&self) -> Option<Instant> {
        let pending = self.pending.as_ref()?;
        (!pending.delivery.written.load(Ordering::Acquire)).then_some(pending.delivery.deadline)
    }

    pub(crate) fn start(
        &mut self,
        request: MaskRequestEvent,
        received: Instant,
        geometry: Geometry,
        workers: &mut JoinSet<Answer>,
        limit: usize,
        retention: &Retention,
    ) -> Result<(), EngineError> {
        if self.cancelled.load(Ordering::Acquire) {
            return Ok(());
        }
        if self.deadline().is_some()
            || self.pending.as_ref().is_some_and(|old| old.id >= request.mask_request_id)
            || request.words_per_mask as usize != geometry.width()
            || request.simulation_tokens.len() > geometry.max_forced()
        {
            return Err(invalid());
        }
        let deadline = received + MASK_WAIT;
        // Count cancelled work until its thread returns, even if Done has
        // already released the corresponding native slot.
        if workers.len() >= limit || Instant::now() >= deadline {
            return Err(unavailable());
        }
        let mut state = WorkerState {
            provider: self.provider.take().ok_or_else(invalid)?,
            commits: std::mem::take(&mut self.commits),
            _retention: retention.clone(),
        };
        let delivery = Arc::new(Delivery {
            deadline,
            cancelled: Arc::clone(&self.cancelled),
            written: AtomicBool::new(false),
        });
        let live = Arc::clone(&delivery);
        let id = request.mask_request_id;
        let task = workers.spawn_blocking(move || {
            let frame = if live.stale() {
                Err(MaskError)
            } else {
                state.provider
                    .compute(MaskInput {
                        committed: &state.commits,
                        simulation_tokens: &request.simulation_tokens,
                        parents: &request.parents,
                        words_per_mask: geometry.width(),
                        max_forced: geometry.max_forced(),
                        cancelled: &live.cancelled,
                    })
                    .and_then(|masks| {
                        if live.stale() {
                            return Err(MaskError);
                        }
                        geometry.encode(&request, masks)
                    })
            };
            state.commits.clear();
            Answer {
                request_id: request.request_id,
                mask_request_id: id,
                frame,
                state,
            }
        });
        self.pending = Some(Pending { id, task: Some(task), delivery });
        Ok(())
    }

    pub(crate) fn owns(&self, error: &JoinError) -> bool {
        self.pending.as_ref().and_then(|pending| pending.task.as_ref())
            .is_some_and(|task| task.id() == error.id())
    }

    pub(crate) fn accept(&mut self, answer: Answer) -> Result<Option<Reply>, EngineError> {
        let Some(pending) = &mut self.pending else {
            return Ok(None);
        };
        if answer.mask_request_id != pending.id || self.cancelled.load(Ordering::Acquire) {
            return Ok(None);
        }
        pending.task = None;
        if pending.delivery.stale() {
            return Err(unavailable());
        }
        self.provider = Some(answer.state.provider);
        if self.commits.is_empty() {
            self.commits = answer.state.commits;
        }
        let frame = answer.frame.map_err(|_| invalid())?;
        Ok(Some(Reply {
            bytes: frame,
            delivery: Arc::clone(&pending.delivery),
        }))
    }
}

impl Drop for Masks {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
        if let Some(task) = self.pending.take().and_then(|pending| pending.task) {
            // Prevent queued work from starting. Running blocking work
            // observes the cancellation flag and remains owned by JoinSet.
            task.abort();
        }
    }
}

fn invalid() -> EngineError {
    EngineError::request("constraint_error", "invalid token mask", false)
}

pub(crate) fn unavailable() -> EngineError {
    EngineError::request("runtime_busy", "token mask unavailable", true)
}
