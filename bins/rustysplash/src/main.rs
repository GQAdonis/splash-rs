//! The RustySplash command line.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use rustysplashd::{ServeArgs, StatusConfig};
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
    /// A YAML configuration file. Environment: RUSTYSPLASH_CONFIG.
    #[arg(long, value_name = "FILE")]
    config: Option<PathBuf>,
    /// The directory of the discovery record. File: home. Environment: RUSTYSPLASH_HOME.
    #[arg(long, value_name = "DIR")]
    home: Option<PathBuf>,
    /// Print the resolved home without contacting the server.
    #[arg(long)]
    print_config: bool,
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
            error.exit_code()
        }
    }
}

fn status(args: StatusArgs) -> ExitCode {
    let config = match StatusConfig::load(args.config, args.home) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("rustysplash: {error}");
            return ExitCode::from(2);
        }
    };
    if args.print_config {
        if let Err(error) = writeln!(io::stdout().lock(), "{}", config.effective()) {
            eprintln!("rustysplash: cannot print the resolved configuration: {error}");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }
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
    match runtime.block_on(read_status(config.home)) {
        Ok(status) => {
            print_status(&status);
            ExitCode::SUCCESS
        }
        Err(Error::NoRunningServer { .. }) => {
            eprintln!("rustysplash: no RustySplash server is running");
            ExitCode::from(3)
        }
        Err(error) => {
            eprintln!("rustysplash: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the discovery record and asks the server it names for its status.
async fn read_status(home: PathBuf) -> Result<Status, Error> {
    Splash::builder()
        .mode(EngineMode::Attach)
        .home(home)
        .build()
        .await?
        .status()
        .await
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
