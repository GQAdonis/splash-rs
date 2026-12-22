//! What the supervisor publishes about the engine.

use bytes::Bytes;
use splash_protocol::{ReadyEvent, StatusDocument, StatusView};

/// The values of the engine's Ready frame, and its process id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadyInfo {
    /// Requests the engine runs at once.
    pub lanes: u32,
    /// The context this engine serves, in tokens. A relaunched engine may
    /// serve less than the first one did.
    pub max_context_tokens: u32,
    /// The model's vocabulary size.
    pub vocabulary_size: u32,
    /// Maximum mask rows including the committed state.
    pub mask_rows: u32,
    /// The tokens that end generation.
    pub stop_tokens: Vec<u32>,
    /// Whether the engine accepts image spans.
    pub vision: bool,
    /// The engine's process id.
    pub pid: u32,
}

impl ReadyInfo {
    pub(crate) fn new(ready: &ReadyEvent, pid: u32) -> Self {
        Self {
            lanes: ready.max_concurrent_requests,
            max_context_tokens: ready.max_context_tokens,
            vocabulary_size: ready.vocabulary_size,
            mask_rows: ready.mask_rows,
            stop_tokens: ready.stop_tokens.clone(),
            vision: ready.vision,
            pid,
        }
    }
}

/// The supervisor's view of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineState {
    /// The first engine is starting. Both values are zero until the engine
    /// reports warm-up progress.
    Starting {
        /// Warm-up steps finished.
        steps_done: u32,
        /// Warm-up steps in all.
        steps: u32,
    },
    /// The engine serves requests.
    Ready(ReadyInfo),
    /// The engine failed and a relaunch is owed or under way.
    Recovering {
        /// The relaunch attempt since the failure, counted from 1.
        attempt: u32,
    },
    /// The engine failed and is not relaunched.
    Failed {
        /// Why relaunching stopped.
        reason: String,
    },
    /// The supervisor was shut down.
    Stopped,
}

impl EngineState {
    /// The state's name, for logs and status output.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Starting { .. } => "starting",
            Self::Ready(_) => "ready",
            Self::Recovering { .. } => "recovering",
            Self::Failed { .. } => "failed",
            Self::Stopped => "stopped",
        }
    }
}

/// The engine's status document: the JSON as written and a typed view of it.
///
/// `Debug` prints the JSON's length and the view, not the bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineStatus {
    document: StatusDocument,
}

impl EngineStatus {
    pub(crate) fn new(document: StatusDocument) -> Self {
        Self { document }
    }

    /// The JSON exactly as the engine wrote it.
    #[must_use]
    pub fn raw_json(&self) -> &Bytes {
        self.document.raw()
    }

    /// The typed view of the top-level keys.
    #[must_use]
    pub fn view(&self) -> &StatusView {
        self.document.view()
    }

    /// Whether the weights are released and no restore is under way, as the
    /// document's `weights` section says.
    pub(crate) fn weights_released(&self) -> bool {
        let flag = |name: &str| {
            self.view()
                .weights
                .as_ref()
                .and_then(|weights| weights.get(name))
                .and_then(|value| value.as_bool())
        };
        flag("released") == Some(true) && flag("restoring") == Some(false)
    }
}
