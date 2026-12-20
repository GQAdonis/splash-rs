//! The public RustySplash library.
//!
//! A host application, and the RustySplash server itself, uses this crate and
//! nothing below it to start or reach an engine and generate text.
//!
//! # Modes
//!
//! [`EngineMode::Managed`] (feature `managed`) runs the engine as a child of
//! the host process and the chat layer inside it. No socket is opened. Before
//! it starts an engine it claims the home directory's engine lock. It can
//! attach instead when a running server owns the lock and publishes a
//! loopback address. [`EngineMode::Attach`] (feature `attach`) only ever
//! talks to a running server over loopback HTTP. [`Splash::mode`] reports the
//! mode in use, which is `Attach` for a managed request that attached.
//!
//! # Handle
//!
//! [`Splash`] is a cheap clone of one shared handle. A managed engine stops
//! when [`Splash::shutdown`] is called or when the last clone is dropped.
//!
//! # Content
//!
//! Nothing here logs message text, generated text or token ids. Engine error
//! messages are private to the caller and excluded from diagnostic formatting.
//!
//! # Runtime
//!
//! The API is async and must be called on a Tokio runtime with its I/O and
//! time drivers enabled. It never builds a runtime of its own; file and
//! tokenizer work runs on the runtime's blocking pool.

#[cfg(feature = "attach")]
mod attach;
mod builder;
#[cfg(any(feature = "managed", feature = "attach"))]
mod discovery;
mod error;
#[cfg(feature = "managed")]
mod generate;
#[cfg(any(feature = "managed", feature = "attach"))]
mod home;
#[cfg(feature = "managed")]
mod locate;
#[cfg(feature = "managed")]
mod managed;
#[cfg(feature = "managed")]
mod salt;
mod splash;
#[cfg(feature = "attach")]
mod sse;
mod status;
mod stream;
mod types;

#[cfg(feature = "managed")]
pub use builder::{DEFAULT_PENDING_LIMIT, EngineReservation, ShutdownHandle};
pub use builder::SplashBuilder;
pub use error::Error;
#[cfg(any(feature = "managed", feature = "attach"))]
pub use home::resolve as resolve_home;
pub use splash::Splash;
pub use status::{LifecycleState, Status};
pub use stream::ChatStream;
pub use types::{
    ChatOutput, ChatRequest, Completion, EngineMode, Event, FinishReason, Message, Role,
    SamplingOptions, Timings, Usage,
};
