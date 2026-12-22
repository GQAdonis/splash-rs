//! Supervisor for the Splash engine, run as a child process.
//!
//! The engine reads protocol frames on stdin, writes events on stdout and logs
//! on stderr, which is discarded. This crate starts it, waits for Ready, routes each event to the
//! request it names, detects a failed engine and relaunches it under the
//! restart policy read from upstream's server (`server/supervision.py` and
//! `server/runtime.py` in the pinned fork). It knows nothing about HTTP, chat
//! templates or tokenizers.
//!
//! # Tasks
//!
//! One reader task owns the engine's stdout and the frame decoder. One writer
//! task owns its stdin and takes whole frames from a bounded channel. A supervisor task owns the child, the routing table
//! and the restart policy; the public handle talks to it over a channel.
//!
//! # Backpressure
//!
//! The pipe has no per-request flow control: an unread stdout stalls every
//! request. The supervisor therefore never waits for a request's consumer. Each
//! request has a buffer the supervisor appends to and the consumer drains;
//! consecutive token batches are merged in it. The buffer is bounded by the
//! request's own `max_output_tokens`, which the supervisor enforces on the
//! engine's output. A constrained request separately buffers new commits
//! until its next mask request. A bounded set of blocking jobs computes masks
//! without waiting on the token consumer or blocking the engine's reader.
//!
//! # Content
//!
//! Token ids are prompt and completion content. Nothing here logs them or puts
//! them in an error; log lines carry request ids, counts, timings and state
//! changes. Engine stderr is discarded: nobody has confirmed that no engine
//! log line carries token ids.
//!
//! # Runtime
//!
//! [`ProcessEngine::start`] must run on a Tokio runtime with its I/O and time
//! drivers enabled.

mod budgets;
mod clock;
mod config;
mod engine;
mod error;
mod launch;
mod masks;
mod observation;
mod pixels;
mod process;
mod rejection;
mod request;
mod restart;
mod routes;
mod serving;
mod shutdown;
mod state;
mod stream;
mod supervisor;

pub use config::EngineConfig;
pub use engine::{Engine, ProcessEngine};
pub use error::EngineError;
pub use masks::{MaskError, MaskInput, MaskProvider, MaskRows};
pub use observation::FrameObserver;
pub use pixels::GenerationImage;
pub use rejection::{NativeRejection, RejectionSink};
pub use request::{Completion, Finish, GenerationOptions, GenerationRequest, RequestEvent};
pub use shutdown::Shutdown;
pub use splash_protocol::{FrameType, Priority, Sampling, StartFailureKind, StatusView, ThinkingBudget};
pub use state::{EngineState, EngineStatus, ReadyInfo};
pub use stream::RequestStream;
