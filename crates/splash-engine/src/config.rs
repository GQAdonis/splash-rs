//! How the engine is started.

use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Duration;

use crate::budgets::DEFAULT_READY_TIMEOUT;

/// The engine's subcommand for serving the frame protocol on its pipes.
const SERVE_SUBCOMMAND: &str = "serve-native";
/// The argument that lets the engine plan a value itself.
const AUTOMATIC: &str = "auto";
/// The option a relaunch carries: the context the first engine served.
const RELAUNCH_CONTEXT_OPTION: &str = "--relaunch-context";

/// What to start and with which options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineConfig {
    /// Path of the engine executable.
    pub binary: PathBuf,
    /// The model directory the engine serves.
    pub model_dir: PathBuf,
    /// Context in tokens; `None` lets the engine plan it (`auto`).
    pub max_context: Option<u32>,
    /// Memory budget in bytes; `None` lets the engine plan it (`auto`).
    pub max_memory_bytes: Option<u64>,
    /// Further engine arguments, passed through unchanged after the two above.
    pub extra_args: Vec<String>,
    /// How long a start may take from spawn to Ready.
    pub ready_timeout: Duration,
    /// Maximum generations awaiting a terminal event, including cancellations.
    pub pending_limit: NonZeroUsize,
}

impl EngineConfig {
    /// The native runtime's default admission limit.
    pub const DEFAULT_PENDING_LIMIT: NonZeroUsize =
        NonZeroUsize::new(64).expect("the default pending limit is positive");

    /// A configuration with automatic context and memory, no extra arguments
    /// and a 600 s ready timeout. Up to 64 generations may be pending.
    #[must_use]
    pub fn new(binary: impl Into<PathBuf>, model_dir: impl Into<PathBuf>) -> Self {
        Self {
            binary: binary.into(),
            model_dir: model_dir.into(),
            max_context: None,
            max_memory_bytes: None,
            extra_args: Vec::new(),
            ready_timeout: DEFAULT_READY_TIMEOUT,
            pending_limit: Self::DEFAULT_PENDING_LIMIT,
        }
    }

    /// The arguments after the executable: `serve-native MODEL CONTEXT MEMORY`,
    /// the extra arguments, and `--relaunch-context N` on a relaunch.
    pub(crate) fn arguments(&self, relaunch_context: Option<u32>) -> Vec<OsString> {
        let automatic = || AUTOMATIC.to_owned();
        let mut arguments: Vec<OsString> = vec![
            SERVE_SUBCOMMAND.into(),
            self.model_dir.clone().into_os_string(),
            self.max_context
                .map_or_else(automatic, |tokens| tokens.to_string())
                .into(),
            self.max_memory_bytes
                .map_or_else(automatic, |bytes| bytes.to_string())
                .into(),
        ];
        arguments.extend(self.extra_args.iter().map(OsString::from));
        if let Some(context) = relaunch_context {
            arguments.push(RELAUNCH_CONTEXT_OPTION.into());
            arguments.push(context.to_string().into());
        }
        arguments
    }
}
