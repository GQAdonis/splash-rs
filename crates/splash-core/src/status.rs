//! What a host is told about the engine.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::types::EngineMode;

/// The engine's lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum LifecycleState {
    /// The engine is starting.
    Starting,
    /// The engine serves requests.
    Ready,
    /// The engine failed and is being relaunched.
    Recovering,
    /// The engine failed and is not relaunched.
    Failed,
    /// The handle was shut down.
    Stopped,
    /// An attached server reported a state this library does not recognize.
    #[serde(other)]
    Unknown,
}

/// The engine's state as [`crate::Splash::status`] reports it.
///
/// As JSON every field is always written; an unknown value is `null`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Status {
    /// The lifecycle state.
    pub state: LifecycleState,
    /// How the process that owns the engine runs it. A server writes
    /// `managed`, and an attached host passes the server's answer on
    /// unchanged; [`crate::Splash::mode`] is the mode of the handle itself.
    pub mode: EngineMode,
    /// The served model's id, such as `mlx-community/Qwen4-35B-A3B-4bit`.
    pub model_id: String,
    /// The engine's process id, while it is ready.
    #[serde(default)]
    pub engine_pid: Option<u32>,
    /// Requests the engine runs at once, while it is ready.
    #[serde(default)]
    pub lanes: Option<u32>,
    /// The context the engine serves, in tokens, while it is ready.
    #[serde(default)]
    pub max_context_tokens: Option<u32>,
    /// Requests the engine holds, where its status document says.
    #[serde(default)]
    pub active_requests: Option<u32>,
    /// Seconds after which a retry may succeed, while the engine recovers.
    #[serde(default)]
    pub retry_after_seconds: Option<u32>,
    /// The engine's own status document, unchanged, when it answered.
    #[serde(default)]
    pub engine: Option<Value>,
}

/// Leave the engine's own JSON out of diagnostics.
impl std::fmt::Debug for Status {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Status")
            .field("state", &self.state)
            .field("mode", &self.mode)
            .field("engine_pid", &self.engine_pid)
            .field("active_requests", &self.active_requests)
            .finish_non_exhaustive()
    }
}
