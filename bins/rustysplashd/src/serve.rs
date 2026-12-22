//! Server start, the sidecar announcement and graceful shutdown.

use std::future::Future;
use std::io::{self, Write};
use std::net::{Ipv4Addr, SocketAddr};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use splash_api::GatewayObserver;
use splash_core::{EngineMode, Error, Splash, SplashBuilder};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::watch;

use crate::config::{Config, ConfigError, ServeArgs};
use crate::logging::init_logging;

/// Why the server did not start, or stopped.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// The configuration cannot be served.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// The operator's configuration report could not be written.
    #[error("cannot print the resolved configuration: {0}")]
    PrintConfig(#[source] io::Error),
    /// The Tokio runtime could not be built.
    #[error("the async runtime could not be started: {0}")]
    Runtime(#[source] io::Error),
    /// The loopback port could not be bound.
    #[error("cannot listen on 127.0.0.1:{port}: {source}")]
    Bind {
        /// The port asked for.
        port: u16,
        /// Why binding failed.
        source: io::Error,
    },
    /// Another process already runs an engine on this Mac.
    #[error(
        "another RustySplash process (pid {pid}) already runs an engine on this Mac; \
         stop it first, or attach to it"
    )]
    EngineAlreadyRunning {
        /// The process id the discovery record names.
        pid: u32,
    },
    /// The engine could not be started, or its address could not be recorded.
    #[error(transparent)]
    Start(Error),
    /// The sidecar's address line could not be written to stdout.
    #[error("cannot write the sidecar address to stdout: {0}")]
    Announce(#[source] io::Error),
    /// The signal handlers could not be installed.
    #[error("cannot install the signal handlers: {0}")]
    Signal(#[source] io::Error),
    /// The HTTP server failed.
    #[error("the HTTP server failed: {0}")]
    Serve(#[source] io::Error),
    /// The deadline elapsed before teardown was acknowledged.
    #[error("shutdown deadline elapsed before cleanup was confirmed")]
    ShutdownTimeout,
    /// The supervisor could not confirm that the engine exited.
    #[error("the engine supervisor could not confirm shutdown")]
    ShutdownUnconfirmed,
    /// The ready engine or its discovery record could not be cleaned up.
    #[error("managed engine cleanup failed: {0}")]
    Shutdown(#[source] Error),
    /// The HTTP server ended without being asked to.
    #[error("the HTTP server ended unexpectedly")]
    ServerEnded,
}

impl ServeError {
    /// Both server entry points use 2 for configuration and 1 for runtime failures.
    pub fn exit_code(&self) -> ExitCode {
        match self {
            Self::Config(_) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        }
    }
}

/// Loads the configuration, starts logging and a multi-thread runtime, and
/// serves until the process is told to stop.
///
/// # Errors
///
/// Everything [`Config::load`] and [`run`] return, and
/// [`ServeError::Runtime`] where the runtime cannot be built.
pub fn serve_blocking(args: ServeArgs, sidecar: bool) -> Result<(), ServeError> {
    let print_config = args.print_config;
    let (config, filter) = Config::load_with_filter(args)?;
    if print_config {
        return writeln!(io::stdout().lock(), "{}", config.effective(sidecar))
            .map_err(ServeError::PrintConfig);
    }
    init_logging(filter);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(ServeError::Runtime)?;
    let outcome = runtime.block_on(run(config, sidecar));
    // A sidecar's read of stdin may still wait on a blocking thread; the
    // runtime is not kept alive for it.
    runtime.shutdown_background();
    outcome
}

/// Serves the HTTP API on 127.0.0.1 until SIGTERM, SIGINT or SIGHUP.
/// A sidecar also stops when stdin reaches its end.
///
/// The server reserves the engine before binding. During model loading
/// `/health` answers 200 and `/ready` 503. Once the engine is ready the server
/// publishes its address in discovery and serves every route. On a stop the
/// server stops admitting requests, drains HTTP, then stops the engine. A second
/// signal or the total shutdown deadline forces immediate engine cleanup.
///
/// A sidecar prints one line `{"address":"127.0.0.1:<port>","pid":<pid>}` on
/// stdout once it listens. Without `sidecar`, stdin is never read and
/// nothing is written to stdout.
///
/// A sidecar reads stdin on a blocking thread, so a caller that owns the
/// runtime should end it with `shutdown_background`, as [`serve_blocking`]
/// does.
///
/// # Errors
///
/// [`ServeError::EngineAlreadyRunning`] where another process owns the
/// engine, [`ServeError::Bind`] where the port cannot be bound,
/// [`ServeError::Start`] where the engine cannot be started, and the other
/// variants for failures of the server itself.
pub async fn run(config: Config, sidecar: bool) -> Result<(), ServeError> {
    run_until(config, sidecar, None, std::future::pending()).await
}

/// Run the foreground daemon with a trusted host observer. The host can
/// learn the bound address from [`GatewayObserver::listening`] and resolve
/// `shutdown` to request the same drain and cleanup as a termination signal.
/// Process signal handlers remain active. Await the result through cleanup.
///
/// # Errors
///
/// Propagates the startup, serving and shutdown errors of [`run`].
pub async fn run_observed(
    config: Config,
    observer: Arc<dyn GatewayObserver>,
    shutdown: impl Future<Output = ()> + Send,
) -> Result<(), ServeError> {
    run_until(config, false, Some(observer), shutdown).await
}

async fn run_until(
    config: Config,
    sidecar: bool,
    observer: Option<Arc<dyn GatewayObserver>>,
    host_stop: impl Future<Output = ()> + Send,
) -> Result<(), ServeError> {
    let mut signals = StopSignals::install()?;
    let port = config.listen_port(sidecar);
    let grace = Duration::from_secs(u64::from(config.grace_seconds));
    let budget = Duration::from_secs(u64::from(config.shutdown_timeout_seconds));
    let api_config = config.api_config();
    let reservation = splash_builder(config)
        .reserve_engine()
        .await
        .map_err(start_error)?;
    // 127.0.0.1 only: never an unspecified address, and ::1 is not opened.
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = TcpListener::bind(loopback)
        .await
        .map_err(|source| ServeError::Bind { port, source })?;
    let address = listener
        .local_addr()
        .map_err(|source| ServeError::Bind { port, source })?;
    if sidecar {
        tokio::task::spawn_blocking(move || announce(address))
            .await
            .map_err(|error| ServeError::Announce(io::Error::other(error)))?
            .map_err(ServeError::Announce)?;
    }
    tracing::info!(
        port = address.port(),
        sidecar,
        "listening on loopback; the engine is starting"
    );

    let (splash_sender, splash_receiver) = watch::channel(None);
    let (stop_sender, stop_receiver) = watch::channel(false);
    let mut server = Box::pin(async move {
        let stop = stop_sent(stop_receiver);
        match observer {
            Some(observer) => {
                splash_api::serve_observed(listener, splash_receiver, api_config, observer, stop)
                    .await
            }
            None => splash_api::serve(listener, splash_receiver, api_config, stop).await,
        }
    });

    let shutdown = reservation.shutdown_handle();
    let mut started = None;
    let mut server_done = false;
    // Keep the handle for discovery cleanup even if publishing fails. Dropping
    // a pending build leaves the supervisor reachable via the shutdown handle.
    let outcome = {
        let serve = async {
            let splash = reservation.build().await?;
            started = Some(splash.clone());
            splash.publish_address(address).await?;
            let _router_told = splash_sender.send(Some(splash)).is_ok();
            tracing::info!(port = address.port(), "the engine is ready");
            std::future::pending::<Result<(), Error>>().await
        };
        tokio::select! {
            biased;
            reason = signals.next() => {
                tracing::info!(reason, "stopping");
                Ok(())
            }
            () = host_stop => Ok(()),
            () = parent_gone(), if sidecar => {
                tracing::info!("stopping after stdin closed");
                Ok(())
            }
            served = &mut server => {
                server_done = true;
                Err(match served {
                    Ok(()) => ServeError::ServerEnded,
                    Err(source) => ServeError::Serve(source),
                })
            }
            result = serve => result.map_err(start_error),
        }
    };

    // One budget covers drain, stop, reap and discovery cleanup. Reserve the
    // last tenth (up to one second) for forced termination and acknowledgement.
    let deadline = tokio::time::Instant::now() + budget;
    let force_at = deadline - (budget / 10).min(Duration::from_secs(1));
    let _server_told = stop_sender.send(true).is_ok();
    let graceful = async {
        if !server_done && tokio::time::timeout(grace, &mut server).await.is_err() {
            tracing::warn!(grace_seconds = grace.as_secs(), "HTTP drain timed out");
        }
        drop(server);
        shutdown.request();
        shutdown.wait_confirmed().await
    };
    // The signal streams remain installed across startup and shutdown.
    // Dropping the graceful future also drops an unfinished HTTP drain.
    let confirmation = tokio::select! {
        biased;
        reason = signals.next() => Err(reason),
        () = tokio::time::sleep_until(force_at) => Err("graceful shutdown timed out"),
        confirmed = graceful => Ok(confirmed),
    };
    let cleanup = async {
        let confirmed = match confirmation {
            Ok(confirmed) => confirmed,
            Err(reason) => {
                tracing::warn!(reason, "forcing engine shutdown");
                shutdown.force();
                shutdown.wait_confirmed().await
            }
        };
        // Keep discovery intact if the supervisor failed or is still reaping.
        if !confirmed {
            return Err(ServeError::ShutdownUnconfirmed);
        }
        if let Some(splash) = started {
            splash.try_shutdown().await.map_err(ServeError::Shutdown)?;
        }
        Ok(())
    };
    tokio::time::timeout_at(deadline, cleanup)
        .await
        .map_err(|_| ServeError::ShutdownTimeout)??;
    outcome
}

/// The builder of the server's engine: Managed, and never attached to
/// another process's engine.
fn splash_builder(config: Config) -> SplashBuilder {
    let mut builder = Splash::builder()
        .mode(EngineMode::Managed)
        .home(config.home)
        .exclusive_engine(true)
        .pending_limit(config.pending_limit)
        .default_deadline(config.request_timeout)
        .pattern_limits(config.pattern_limits)
        .model_dir(config.model)
        .extra_engine_args(config.extra_engine_args);
    if let Some(binary) = config.engine_binary {
        builder = builder.engine_binary(binary);
    }
    if let Some(tokens) = config.max_context {
        builder = builder.max_context(tokens);
    }
    if let Some(bytes) = config.max_memory_bytes {
        builder = builder.max_memory_bytes(bytes);
    }
    builder
}

/// Prints the one line a parent application reads from a sidecar's stdout.
fn announce(address: SocketAddr) -> io::Result<()> {
    let line = serde_json::json!({
        "address": address.to_string(),
        "pid": std::process::id(),
    });
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{line}")?;
    stdout.flush()
}

fn start_error(error: Error) -> ServeError {
    match error {
        Error::EngineAlreadyRunning { pid } => ServeError::EngineAlreadyRunning { pid },
        other => ServeError::Start(other),
    }
}

/// Resolves once the stop flag is set, or its sender is gone.
async fn stop_sent(mut stop: watch::Receiver<bool>) {
    let _set_or_closed = stop.wait_for(|stop| *stop).await.is_ok();
}

struct StopSignals {
    terminate: Signal,
    interrupt: Signal,
    hangup: Signal,
}

impl StopSignals {
    fn install() -> Result<Self, ServeError> {
        Ok(Self {
            terminate: signal(SignalKind::terminate()).map_err(ServeError::Signal)?,
            interrupt: signal(SignalKind::interrupt()).map_err(ServeError::Signal)?,
            hangup: signal(SignalKind::hangup()).map_err(ServeError::Signal)?,
        })
    }

    async fn next(&mut self) -> &'static str {
        // Signal::recv preserves any unread notification across cancellation.
        tokio::select! {
            _ = self.terminate.recv() => "SIGTERM",
            _ = self.interrupt.recv() => "SIGINT",
            _ = self.hangup.recv() => "SIGHUP",
        }
    }
}

/// Resolves when stdin reaches its end: the parent that held the other end
/// is gone. What the parent writes is read and dropped.
async fn parent_gone() {
    let mut stdin = tokio::io::stdin();
    let mut scratch = [0_u8; 256];
    loop {
        match stdin.read(&mut scratch).await {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}
