//! How a host describes the RustySplash it wants.

#[cfg(feature = "managed")]
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Duration;

use crate::error::Error;
use crate::splash::Splash;
use crate::types::EngineMode;

/// A request may take this long unless the host or the request says less.
const DEFAULT_DEADLINE: Duration = Duration::from_secs(600);

/// Default number of outstanding requests a managed engine accepts.
#[cfg(feature = "managed")]
pub const DEFAULT_PENDING_LIMIT: NonZeroUsize = splash_engine::EngineConfig::DEFAULT_PENDING_LIMIT;

/// Builds a [`Splash`]. Make one with [`Splash::builder`].
#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "managed"), allow(dead_code))]
pub struct SplashBuilder {
    mode: EngineMode,
    model_dir: Option<PathBuf>,
    engine_binary: Option<PathBuf>,
    max_context: Option<u32>,
    #[cfg(feature = "managed")]
    pending_limit: NonZeroUsize,
    #[cfg(feature = "managed")]
    pattern_limits: crate::PatternLimits,
    max_memory_bytes: Option<u64>,
    extra_engine_args: Vec<String>,
    home: Option<PathBuf>,
    default_deadline: Duration,
    exclusive_engine: bool,
}

impl SplashBuilder {
    pub(crate) fn new() -> Self {
        Self {
            mode: EngineMode::Managed,
            model_dir: None,
            engine_binary: None,
            max_context: None,
            #[cfg(feature = "managed")]
            pending_limit: DEFAULT_PENDING_LIMIT,
            #[cfg(feature = "managed")]
            pattern_limits: crate::PatternLimits::default(),
            max_memory_bytes: None,
            extra_engine_args: Vec::new(),
            home: None,
            default_deadline: DEFAULT_DEADLINE,
            exclusive_engine: false,
        }
    }

    /// The engine mode. The default is [`EngineMode::Managed`].
    #[must_use]
    pub fn mode(mut self, mode: EngineMode) -> Self {
        self.mode = mode;
        self
    }

    /// The installed model directory a managed engine serves. Its last two
    /// path components, joined by `/`, are the served model's id. Managed
    /// mode needs it unless it attaches to a running server.
    #[must_use]
    pub fn model_dir(mut self, model_dir: impl Into<PathBuf>) -> Self {
        self.model_dir = Some(model_dir.into());
        self
    }

    /// The engine binary. If omitted, the library looks for `splash` beside
    /// the host executable. `splash.metallib` must be beside the binary.
    #[must_use]
    pub fn engine_binary(mut self, engine_binary: impl Into<PathBuf>) -> Self {
        self.engine_binary = Some(engine_binary.into());
        self
    }

    /// The context a managed engine serves, in tokens. Without it the engine
    /// plans the context itself.
    #[must_use]
    pub fn max_context(mut self, tokens: u32) -> Self {
        self.max_context = Some(tokens);
        self
    }

    /// Bound outstanding requests to a managed engine. Further submissions
    /// return [`Error::EngineBusy`] until capacity is available. An attached
    /// host uses the running server's limit.
    #[cfg(feature = "managed")]
    #[must_use]
    pub fn pending_limit(mut self, limit: NonZeroUsize) -> Self {
        self.pending_limit = limit;
        self
    }

    /// Tighten the Managed host's schema search deadline and cumulative
    /// matching-thread CPU budget. An attached host uses its server's policy.
    #[cfg(feature = "managed")]
    #[must_use]
    pub fn pattern_limits(mut self, limits: crate::PatternLimits) -> Self {
        self.pattern_limits = limits;
        self
    }

    /// The memory a managed engine may use, in bytes. Without it the engine
    /// plans its memory itself.
    #[must_use]
    pub fn max_memory_bytes(mut self, bytes: u64) -> Self {
        self.max_memory_bytes = Some(bytes);
        self
    }

    /// Further arguments for a managed engine, passed through unchanged.
    #[must_use]
    pub fn extra_engine_args<I, S>(mut self, arguments: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.extra_engine_args = arguments.into_iter().map(Into::into).collect();
        self
    }

    /// The directory that holds the discovery record and the install salt.
    /// Defaults to `~/Library/Application Support/RustySplash`.
    #[must_use]
    pub fn home(mut self, home: impl Into<PathBuf>) -> Self {
        self.home = Some(home.into());
        self
    }

    /// How long a request may take where it names no shorter deadline. The
    /// default is 10 minutes.
    #[must_use]
    pub fn default_deadline(mut self, deadline: Duration) -> Self {
        self.default_deadline = deadline;
        self
    }

    /// Whether this host must own the engine. With `true` a managed start
    /// never attaches: where another process already runs an engine it fails
    /// with [`Error::EngineAlreadyRunning`]. The server sets this.
    #[must_use]
    pub fn exclusive_engine(mut self, exclusive: bool) -> Self {
        self.exclusive_engine = exclusive;
        self
    }

    /// Starts a managed engine and waits until it is ready, or attaches to
    /// the running server.
    ///
    /// # Errors
    ///
    /// [`Error::Start`] for a missing file, a model that cannot be served, an
    /// engine that refuses to start or a mode that is not compiled in;
    /// [`Error::EngineAlreadyRunning`] where another process owns the engine
    /// and this host may not attach to it; [`Error::NoRunningServer`] where
    /// Attach finds no server; [`Error::Io`] where the home directory or the
    /// server cannot be reached.
    pub async fn build(self) -> Result<Splash, Error> {
        let default_deadline = self.default_deadline;
        let backend = self.start_backend().await?;
        Ok(Splash::new(backend, default_deadline))
    }
}

#[cfg(not(any(feature = "managed", feature = "attach")))]
impl SplashBuilder {
    async fn start_backend(self) -> Result<Box<dyn crate::splash::Backend>, Error> {
        Err(Error::Start {
            message: "this build of splash-core has neither the managed nor the attach feature"
                .to_owned(),
        })
    }
}

#[cfg(any(feature = "managed", feature = "attach"))]
mod start {
    use std::path::Path;
    #[cfg(feature = "managed")]
    use std::path::PathBuf;

    use super::SplashBuilder;
    use crate::discovery::{self, Record};
    use crate::error::Error;
    use crate::home::{self, blocking};
    use crate::splash::Backend;
    use crate::types::EngineMode;

    impl SplashBuilder {
        pub(super) async fn start_backend(self) -> Result<Box<dyn Backend>, Error> {
            let home = home::resolve(self.home.as_deref())?;
            let mode = self.mode;
            let exclusive = self.exclusive_engine;
            let live = match mode {
                #[cfg(feature = "managed")]
                EngineMode::Managed => match self.claim(&home).await? {
                    Claim::Reserved(reservation) => return reservation.start().await,
                    Claim::Running(record) => Some(record),
                },
                _ => {
                    let home = home.clone();
                    blocking(move || discovery::read_live(&home)).await??
                }
            };
            match (mode, live) {
                (EngineMode::Attach, Some(record)) => attach(&record, &home).await,
                (EngineMode::Attach, None) => Err(Error::NoRunningServer {
                    record: discovery::path(&home),
                }),
                (EngineMode::Managed, Some(record)) => {
                    if exclusive || record.address.is_none() {
                        return Err(Error::EngineAlreadyRunning { pid: record.pid });
                    }
                    attach_instead(&record, &home).await
                }
                (EngineMode::Managed, None) => Err(Error::Start {
                    message: "no server is running to attach to, and starting an engine needs the \
                              managed feature of splash-core"
                        .to_owned(),
                }),
            }
        }
    }

    /// Attach mode proper: the record must name a server.
    #[cfg(feature = "attach")]
    async fn attach(record: &Record, home: &Path) -> Result<Box<dyn Backend>, Error> {
        let record_path = discovery::path(home);
        let backend = crate::attach::AttachBackend::connect(record, &record_path).await?;
        Ok(Box::new(backend))
    }

    #[cfg(not(feature = "attach"))]
    async fn attach(_record: &Record, _home: &Path) -> Result<Box<dyn Backend>, Error> {
        Err(Error::Start {
            message: "Attach mode needs the attach feature of splash-core".to_owned(),
        })
    }

    /// A managed start that found a running server in the same home.
    #[cfg(feature = "attach")]
    async fn attach_instead(record: &Record, home: &Path) -> Result<Box<dyn Backend>, Error> {
        tracing::info!(
            server_pid = record.pid,
            "a server already runs an engine; attaching instead of starting another"
        );
        attach(record, home).await
    }

    #[cfg(not(feature = "attach"))]
    async fn attach_instead(record: &Record, _home: &Path) -> Result<Box<dyn Backend>, Error> {
        Err(Error::EngineAlreadyRunning { pid: record.pid })
    }

    #[cfg(feature = "managed")]
    enum Claim {
        Reserved(EngineReservation),
        Running(Record),
    }

    /// Exclusive ownership of a managed engine slot. Drop it to cancel
    /// startup without launching a process, or call [`Self::build`] once.
    #[cfg(feature = "managed")]
    #[must_use]
    pub struct EngineReservation {
        settings: crate::managed::ManagedSettings,
        default_deadline: std::time::Duration,
    }

    /// Stop one reserved engine, even while its first launch is in progress.
    /// A handle cannot affect an engine started by a later reservation.
    #[cfg(feature = "managed")]
    #[derive(Clone, Debug)]
    pub struct ShutdownHandle(splash_engine::Shutdown);

    #[cfg(feature = "managed")]
    impl ShutdownHandle {
        /// Request a graceful stop, or prevent an unstarted engine from launching.
        pub fn request(&self) {
            self.0.request();
        }

        /// Escalate to immediate termination.
        pub fn force(&self) {
            self.0.force();
        }

        /// Wait for teardown, or return immediately if launch has not begun.
        /// If the OS cannot reap a killed child within the stop budget, the
        /// supervisor retains the engine lock and continues waiting in the background.
        pub async fn wait(&self) {
            self.0.wait().await;
        }

        /// Return whether teardown was confirmed or no supervisor started.
        /// A failed join or a child still being reaped returns `false`.
        pub async fn wait_confirmed(&self) -> bool {
            self.0.wait_confirmed().await
        }
    }

    #[cfg(feature = "managed")]
    impl SplashBuilder {
        /// Claim the engine before binding a listener. Unlike [`Self::build`],
        /// this operation never attaches or starts loading a model.
        ///
        /// # Errors
        ///
        /// Returns [`Error::EngineAlreadyRunning`] for a published owner,
        /// [`Error::Start`] if the owner is transitioning, the mode is Attach
        /// or the model directory is missing, and [`Error::Io`] on file errors.
        pub async fn reserve_engine(self) -> Result<EngineReservation, Error> {
            if self.mode != EngineMode::Managed {
                return Err(Error::Start {
                    message: "only Managed mode can reserve an engine".to_owned(),
                });
            }
            let home = home::resolve(self.home.as_deref())?;
            match self.claim(&home).await? {
                Claim::Reserved(reservation) => Ok(reservation),
                Claim::Running(record) => Err(Error::EngineAlreadyRunning { pid: record.pid }),
            }
        }

        async fn claim(self, home: &Path) -> Result<Claim, Error> {
            let home = home.to_path_buf();
            blocking(move || self.claim_blocking(home)).await?
        }

        fn claim_blocking(self, home: PathBuf) -> Result<Claim, Error> {
            let Some(lock) = discovery::try_claim(&home)? else {
                return discovery::read_live(&home)?
                    .map(Claim::Running)
                    .ok_or_else(|| Error::Start {
                        message: "another engine owner is starting or stopping".to_owned(),
                    });
            };
            let Some(model_dir) = self.model_dir else {
                return Err(Error::Start {
                    message: "Managed mode needs a model directory (SplashBuilder::model_dir)"
                        .to_owned(),
                });
            };
            let model_id = model_id(&model_dir)?;
            let owner = discovery::Owner::new(home, lock, &model_id)?;
            let settings = crate::managed::ManagedSettings {
                model_dir,
                model_id,
                engine_binary: self.engine_binary,
                max_context: self.max_context,
                pending_limit: self.pending_limit,
                pattern_limits: self.pattern_limits,
                max_memory_bytes: self.max_memory_bytes,
                extra_engine_args: self.extra_engine_args,
                owner,
                shutdown: splash_engine::Shutdown::default(),
            };
            Ok(Claim::Reserved(EngineReservation {
                settings,
                default_deadline: self.default_deadline,
            }))
        }
    }

    #[cfg(feature = "managed")]
    impl EngineReservation {
        /// Get a control handle before starting a potentially long model load.
        #[must_use]
        pub fn shutdown_handle(&self) -> ShutdownHandle {
            ShutdownHandle(self.settings.shutdown.clone())
        }

        /// Launch the reserved engine and wait for it to be ready.
        ///
        /// # Errors
        ///
        /// Returns the managed startup errors of [`SplashBuilder::build`].
        pub async fn build(self) -> Result<crate::Splash, Error> {
            let deadline = self.default_deadline;
            Ok(crate::Splash::new(self.start().await?, deadline))
        }

        async fn start(self) -> Result<Box<dyn Backend>, Error> {
            let backend = crate::managed::ManagedBackend::start(self.settings).await?;
            Ok(Box::new(backend))
        }
    }

    /// The served model's id: the last two components of its directory,
    /// joined by `/`, such as `mlx-community/Qwen4-35B-A3B-4bit`.
    #[cfg(feature = "managed")]
    fn model_id(model_dir: &Path) -> Result<String, Error> {
        use std::path::Component;

        let mut names: Vec<String> = model_dir
            .components()
            .rev()
            .filter_map(|component| match component {
                Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
                _ => None,
            })
            .take(2)
            .collect();
        if names.is_empty() {
            return Err(Error::Start {
                message: format!(
                    "the model directory {} has no name to serve the model under",
                    model_dir.display()
                ),
            });
        }
        names.reverse();
        Ok(names.join("/"))
    }
}

#[cfg(feature = "managed")]
pub use start::{EngineReservation, ShutdownHandle};
