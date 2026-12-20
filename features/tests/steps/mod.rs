//! Step definitions of the Phase 1 scenarios, one module per feature file.
//!
//! `Given` and `When` steps record what they observe, including a failure to
//! set something up; only `Then` steps judge. A scenario therefore always
//! fails at the condition it is about.

mod library;
mod proto;
pub mod receipt;
mod server;
mod sidecar;
pub mod world;
