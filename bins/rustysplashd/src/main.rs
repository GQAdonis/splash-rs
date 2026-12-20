//! The RustySplash server.

use std::process::ExitCode;

use clap::Parser;
use rustysplashd::ServeArgs;

/// Serves a Qwen model to this Mac over loopback HTTP.
#[derive(Debug, Parser)]
#[command(name = "rustysplashd", version, about)]
struct Cli {
    #[command(flatten)]
    serve: ServeArgs,
    /// Run for a parent application: listen on a free port unless one is
    /// set, print one JSON line with the address on stdout, and exit when
    /// stdin closes.
    #[arg(long)]
    sidecar: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match rustysplashd::serve_blocking(cli.serve, cli.sidecar) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rustysplashd: {error}");
            ExitCode::FAILURE
        }
    }
}
