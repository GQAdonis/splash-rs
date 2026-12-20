//! Support code for the behaviour scenarios.
//!
//! The scenarios of a phase run once, at the end of that phase, against the
//! real server, the real engine and a real model. This crate holds what they
//! share: where the fixtures are, how a server or a host program is started
//! and stopped, how a stream is read and what the process table says.
//!
//! # Content
//!
//! Nothing here keeps, prints or returns generated text or token ids. A
//! stream is reduced to counts and state names as it is read.

pub mod codec;
mod error;
pub mod evidence;
pub mod fixtures;
pub mod golden;
pub mod host;
pub mod http;
pub mod probe;
pub mod procs;
pub mod scratch;
pub mod server;

pub use error::SupportError;
