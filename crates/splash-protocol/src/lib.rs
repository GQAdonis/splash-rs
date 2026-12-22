//! Frame codec for the Splash engine protocol, version 20.
//!
//! The engine is a child process that reads client frames on stdin and writes
//! events on stdout. This crate turns typed messages into those bytes and back.
//! It performs no I/O and knows nothing about processes, Tokio or HTTP.
//!
//! The layouts follow `vendor/splash/runtime/engine/Protocol.hpp` and
//! `Protocol.cpp`, and the event validation follows the reference client in
//! `vendor/splash/server/protocol.py`. Every integer is little-endian and every
//! `f32` travels as its IEEE bit pattern. There is no version negotiation: a
//! header whose version is not [`limits::PROTOCOL_VERSION`] is an error.
//!
//! Token ids are prompt and completion content. No error in this crate carries
//! them, and the `Debug` output of the types that hold them prints counts only.

mod client;
mod decoder;
mod enums;
mod error;
mod event;
mod event_decode;
mod header;
pub mod limits;
mod mask;
mod pixels;
mod request;
mod request_rules;
mod status;
mod text_request;
mod wire;

pub use client::{
    ClientFrame, encode_cancel, encode_release_request, encode_status_request, encode_stop,
};
pub use decoder::FrameDecoder;
pub use enums::{
    CapacityLimit, ConstraintMode, FailureClass, FinishReason, FrameDirection, FrameType,
    IssueCode, Priority, ReuseEnd, ShortfallBound, StartFailureKind, StateSource,
};
pub use error::ProtocolError;
pub use event::{
    DoneEvent, ErrorEvent, Event, MaskRequestEvent, PixelsRequestEvent, PromptProgressEvent,
    ReadyEvent, StartEvent, StartFailedEvent, StatusJsonEvent, TokensEvent, WarmingEvent,
};
pub use header::{Frame, FrameHeader, PayloadBounds, payload_bounds};
pub use mask::MaskResponse;
pub use pixels::ImagePixels;
pub use request::{
    FLAG_IGNORE_END_OF_SEQUENCE, FLAG_RETURN_PROGRESS, FLAG_STRICT_THINKING,
    FLAG_THINKING_RETURNS, ImageSpan, REQUEST_FLAG_MASK, RequestFrame, Sampling, ThinkingBudget,
};
pub use status::{StatusDocument, StatusView};
pub use text_request::TextRequest;
