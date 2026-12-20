//! Logs: one line per event on stderr.

use std::io::IsTerminal;

use tracing_subscriber::EnvFilter;

/// Send log events to stderr with the resolved configuration's filter.
/// Nothing is written to stdout. A second call changes nothing.
pub fn init_logging(directives: &str) {
    let filter = EnvFilter::try_new(directives).unwrap_or_else(|_| EnvFilter::new("info"));
    // The only failure is a subscriber that is already installed, which is
    // the state this function is asked for.
    let _already_installed = tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .with_env_filter(filter)
        .try_init()
        .is_err();
}
