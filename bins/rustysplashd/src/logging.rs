//! Logs: one line per event on stderr.

use std::io::IsTerminal;

use tracing_subscriber::EnvFilter;

/// The environment variable that sets the log level or filter directives.
const LOG_VARIABLE: &str = "RUSTYSPLASH_LOG";
/// The level where the variable is unset or cannot be read.
const DEFAULT_DIRECTIVES: &str = "info";

/// Sends log events to stderr at the level `RUSTYSPLASH_LOG` names (default
/// `info`). Nothing is written to stdout. A second call changes nothing.
pub fn init_logging() {
    let directives = std::env::var(LOG_VARIABLE)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_DIRECTIVES.to_owned());
    let filter =
        EnvFilter::try_new(&directives).unwrap_or_else(|_| EnvFilter::new(DEFAULT_DIRECTIVES));
    // The only failure is a subscriber that is already installed, which is
    // the state this function is asked for.
    let _already_installed = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .with_env_filter(filter)
        .try_init()
        .is_err();
}
