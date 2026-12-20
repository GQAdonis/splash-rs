//! Server start, the sidecar announcement and graceful shutdown.

use std::future::Future;
use std::io::{self, Write};
use std::net::{Ipv4Addr, SocketAddr};
use std::pin::Pin;
use std::time::Duration;

use splash_api::ApiConfig;
use splash_core::{EngineMode, Error, Splash, SplashBuilder};
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::signal::unix::{SignalKind, signal};
use tokio::sync::watch;
use tokio::task::{JoinError, JoinHandle};

use crate::config::{Config, ConfigError, DEFAULT_PORT, ServeArgs};
use crate::logging::init_logging;

/// How long requests in flight may take to finish after a stop is asked for.
const GRACE: Duration = Duration::from_secs(5);
/// How long a start that could not bind its port waits to learn whether
/// another server holds the engine, which is the better thing to report.
const RECORD_CHECK: Duration = Duration::from_secs(2);

/// Why the server did not start, or stopped.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    /// The configuration cannot be served.
    #[error(transparent)]
    Config(#[from] ConfigError),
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
    /// The HTTP server ended without being asked to.
    #[error("the HTTP server ended unexpectedly")]
    ServerEnded,
}

/// What has happened so far, for the shutdown that follows.
#[derive(Default)]
struct Progress {
    /// The handle, once the engine is ready.
    splash: Option<Splash>,
    /// Whether the engine start has ended, well or badly.
    build_done: bool,
    /// Whether the HTTP server task has ended.
    server_done: bool,
}

/// Loads the configuration, starts logging and a multi-thread runtime, and
/// serves until the process is told to stop.
///
/// # Errors
///
/// Everything [`Config::load`] and [`run`] return, and
/// [`ServeError::Runtime`] where the runtime cannot be built.
pub fn serve_blocking(args: ServeArgs, sidecar: bool) -> Result<(), ServeError> {
    init_logging();
    let config = Config::load(args)?;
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

/// Serves the HTTP API on 127.0.0.1 until SIGTERM or SIGINT, or, for a
/// sidecar, until stdin reaches its end.
///
/// The listener is bound first, so `/health` answers 200 and `/ready` 503
/// while the engine loads. Once the engine is ready the listening address is
/// written to the discovery record and every route serves. On a stop the
/// server takes no new connection, gives requests in flight 5 seconds, then
/// stops the engine, which removes the discovery record.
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
    let port = config.port.unwrap_or(if sidecar { 0 } else { DEFAULT_PORT });
    let build = splash_builder(config).build();
    tokio::pin!(build);
    // 127.0.0.1 only: never an unspecified address, and ::1 is not opened.
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let listener = match TcpListener::bind(loopback).await {
        Ok(listener) => listener,
        Err(source) => return Err(bind_failure(build, port, source).await),
    };
    let address = listener
        .local_addr()
        .map_err(|source| ServeError::Bind { port, source })?;
    if sidecar {
        announce(address).map_err(ServeError::Announce)?;
    }
    tracing::info!(
        port = address.port(),
        sidecar,
        "listening on loopback; the engine is starting"
    );

    let (splash_sender, splash_receiver) = watch::channel(None);
    let (stop_sender, stop_receiver) = watch::channel(false);
    let app = splash_api::router_with_state(splash_receiver, ApiConfig::default());
    let mut server = tokio::spawn(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(stop_sent(stop_receiver))
            .await
    });

    let mut progress = Progress::default();
    let outcome = serve_until_stopped(
        build,
        &mut server,
        &splash_sender,
        address,
        sidecar,
        &mut progress,
    )
    .await;

    // The server task may already be gone, and with it the receiver.
    let _server_told = stop_sender.send(true).is_ok();
    if !progress.server_done && tokio::time::timeout(GRACE, &mut server).await.is_err() {
        tracing::warn!(
            grace_seconds = GRACE.as_secs(),
            "requests were still in flight when the grace period ended"
        );
        server.abort();
    }
    if let Some(splash) = progress.splash.take() {
        splash.shutdown().await;
    }
    // An engine start that has not ended is dropped with this function,
    // which stops the engine it was starting.
    outcome
}

/// The builder of the server's engine: Managed, and never attached to
/// another process's engine.
fn splash_builder(config: Config) -> SplashBuilder {
    let mut builder = Splash::builder()
        .mode(EngineMode::Managed)
        .exclusive_engine(true)
        .model_dir(config.model)
        .extra_engine_args(config.extra_engine_args);
    if let Some(home) = config.home {
        builder = builder.home(home);
    }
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

/// Why the port could not be bound. A second server on the default port
/// fails here before its engine start reads the discovery record, so that
/// start is given a moment to say whether another server owns the engine.
async fn bind_failure<F>(mut build: Pin<&mut F>, port: u16, source: io::Error) -> ServeError
where
    F: Future<Output = Result<Splash, Error>>,
{
    if source.kind() == io::ErrorKind::AddrInUse {
        match tokio::time::timeout(RECORD_CHECK, build.as_mut()).await {
            Ok(Err(Error::EngineAlreadyRunning { pid })) => {
                return ServeError::EngineAlreadyRunning { pid };
            }
            Ok(Ok(splash)) => splash.shutdown().await,
            // Another failure, or a start still under way that is dropped
            // with the caller: the port is what to report.
            Ok(Err(_)) | Err(_) => {}
        }
    }
    ServeError::Bind { port, source }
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

/// Waits for the engine, then for a stop. Returns `Ok` for a stop that was
/// asked for and the error for everything else that ends the server.
async fn serve_until_stopped<F>(
    mut build: Pin<&mut F>,
    server: &mut JoinHandle<io::Result<()>>,
    splash_sender: &watch::Sender<Option<Splash>>,
    address: SocketAddr,
    sidecar: bool,
    progress: &mut Progress,
) -> Result<(), ServeError>
where
    F: Future<Output = Result<Splash, Error>>,
{
    let stop = stop_requested(sidecar);
    tokio::pin!(stop);
    loop {
        // Cancellation: every branch polls a future that outlives this
        // `select!` (`build` and `stop` are pinned by the caller and above,
        // `server` is a task handle), so a branch that loses a round loses
        // nothing and is polled again on the next round.
        tokio::select! {
            built = build.as_mut(), if !progress.build_done => {
                progress.build_done = true;
                let splash = built.map_err(start_error)?;
                progress.splash = Some(splash.clone());
                splash.publish_address(address).await.map_err(start_error)?;
                // The router holds the receiver for as long as it serves.
                let _router_told = splash_sender.send(Some(splash)).is_ok();
                tracing::info!(port = address.port(), "the engine is ready; serving");
            }
            reason = &mut stop => {
                let reason = reason?;
                tracing::info!(reason, "stopping");
                return Ok(());
            }
            served = &mut *server => {
                progress.server_done = true;
                return Err(server_ended(served));
            }
        }
    }
}

fn start_error(error: Error) -> ServeError {
    match error {
        Error::EngineAlreadyRunning { pid } => ServeError::EngineAlreadyRunning { pid },
        other => ServeError::Start(other),
    }
}

fn server_ended(served: Result<io::Result<()>, JoinError>) -> ServeError {
    match served {
        Ok(Err(source)) => ServeError::Serve(source),
        Ok(Ok(())) | Err(_) => ServeError::ServerEnded,
    }
}

/// Resolves once the stop flag is set, or its sender is gone.
async fn stop_sent(mut stop: watch::Receiver<bool>) {
    let _set_or_closed = stop.wait_for(|stop| *stop).await.is_ok();
}

/// Resolves with what asked the server to stop: SIGTERM, SIGINT or, for a
/// sidecar, the end of stdin.
async fn stop_requested(sidecar: bool) -> Result<&'static str, ServeError> {
    let mut terminate = signal(SignalKind::terminate()).map_err(ServeError::Signal)?;
    let mut interrupt = signal(SignalKind::interrupt()).map_err(ServeError::Signal)?;
    // Cancellation: `Signal::recv` is cancellation-safe, and the first branch
    // to finish ends the server, so dropping `parent_gone` mid-read loses
    // only bytes that are discarded anyway.
    tokio::select! {
        _ = terminate.recv() => Ok("SIGTERM"),
        _ = interrupt.recv() => Ok("SIGINT"),
        () = parent_gone(), if sidecar => Ok("stdin closed"),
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
