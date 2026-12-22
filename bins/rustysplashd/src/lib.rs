//! Configuration and start-up shared by `rustysplashd` and `rustysplash serve`.
//!
//! [`ServeArgs`] are the command-line flags, [`Config::load`] layers them over
//! the environment and an optional YAML file, and [`run`] serves the HTTP API
//! on loopback until the process is told to stop. [`serve_blocking`] does all
//! of that on a runtime of its own.

mod config;
mod logging;
mod serve;

pub use config::{Config, ConfigError, DEFAULT_PORT, ServeArgs, StatusConfig};
pub use logging::init_logging;
pub use serve::{ServeError, run, run_observed, serve_blocking};
