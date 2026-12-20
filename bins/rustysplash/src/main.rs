//! The RustySplash command line.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use rustysplashd::ServeArgs;
use splash_core::{EngineMode, Error, LifecycleState, Splash, Status};

/// Runs and inspects a RustySplash server on this Mac.
#[derive(Debug, Parser)]
#[command(name = "rustysplash", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
#[allow(clippy::large_enum_variant)]
enum Command {
    /// Serve a model in the foreground, as rustysplashd does.
    Serve(ServeArgs),
    /// Print the state of the server running on this Mac.
    Status(StatusArgs),
}

#[derive(Debug, Args)]
struct StatusArgs {
    /// The directory of the discovery record.
    #[arg(long, value_name = "DIR", env = "RUSTYSPLASH_HOME")]
    home: Option<PathBuf>,
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Serve(args) => serve(args),
        Command::Status(args) => status(args),
    }
}

fn serve(args: ServeArgs) -> ExitCode {
    match rustysplashd::serve_blocking(args, false) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rustysplash: {error}");
            ExitCode::FAILURE
        }
    }
}

fn status(args: StatusArgs) -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("rustysplash: the async runtime could not be started: {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(read_status(args.home)) {
        Ok(status) => {
            print_status(&status);
            ExitCode::SUCCESS
        }
        Err(Error::NoRunningServer { .. }) => {
            println!("no RustySplash server is running");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("rustysplash: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the discovery record and asks the server it names for its status.
async fn read_status(home: Option<PathBuf>) -> Result<Status, Error> {
    let mut builder = Splash::builder().mode(EngineMode::Attach);
    if let Some(home) = home.filter(|path| !path.as_os_str().is_empty()) {
        builder = builder.home(home);
    }
    builder.build().await?.status().await
}

fn print_status(status: &Status) {
    println!("state: {}", state_name(status.state));
    println!("mode: {}", mode_name(status.mode));
    println!("model: {}", status.model_id);
    println!("engine pid: {}", known(status.engine_pid));
    println!("lanes: {}", known(status.lanes));
    println!("context limit: {}", known(status.max_context_tokens));
    println!("active requests: {}", known(status.active_requests));
}

fn state_name(state: LifecycleState) -> &'static str {
    match state {
        LifecycleState::Starting => "starting",
        LifecycleState::Ready => "ready",
        LifecycleState::Recovering => "recovering",
        LifecycleState::Failed => "failed",
        LifecycleState::Stopped => "stopped",
        _ => "unknown",
    }
}

fn mode_name(mode: EngineMode) -> &'static str {
    match mode {
        EngineMode::Managed => "managed",
        EngineMode::Attach => "attach",
        _ => "unknown",
    }
}

fn known(value: Option<u32>) -> String {
    value.map_or_else(|| "unknown".to_owned(), |number| number.to_string())
}
