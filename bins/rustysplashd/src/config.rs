//! Configuration: built-in defaults, overridden by a YAML file, overridden by
//! `RUSTYSPLASH_` environment variables, overridden by flags.
//!
//! Every setting has one name in three spellings: the YAML key
//! `engine.max_context`, the variable `RUSTYSPLASH_ENGINE_MAX_CONTEXT` and the
//! flag `--engine-max-context`. No flag has a parser default, so a flag that
//! is not given never hides what the environment or the file sets, and an
//! environment variable that is set but empty sets nothing except for an
//! explicitly empty log filter, which is invalid.

use std::ffi::OsString;
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

use serde::Deserialize;
use splash_api::{AllowedHosts, ApiConfig};
use splash_core::PatternLimits;
use tracing_subscriber::EnvFilter;

/// The port a server listens on where nothing sets one.
pub const DEFAULT_PORT: u16 = 8080;
/// The only bind setting Phase 1 serves.
const LOOPBACK: &str = "loopback";

const CONFIG_VARIABLE: &str = "RUSTYSPLASH_CONFIG";
const HOME_VARIABLE: &str = "RUSTYSPLASH_HOME";
const LOG_VARIABLE: &str = "RUSTYSPLASH_LOG";
const BODY_LIMIT_VARIABLE: &str = "RUSTYSPLASH_SERVER_BODY_LIMIT_BYTES";
const REQUEST_TIMEOUT_VARIABLE: &str = "RUSTYSPLASH_SERVER_REQUEST_TIMEOUT_SECONDS";
const PATTERN_MATCH_TIMEOUT_VARIABLE: &str = "RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US";
const PATTERN_CPU_BUDGET_VARIABLE: &str = "RUSTYSPLASH_PATTERN_CPU_BUDGET_US";
const GRACE_VARIABLE: &str = "RUSTYSPLASH_SERVER_GRACE_SECONDS";
const SHUTDOWN_VARIABLE: &str = "RUSTYSPLASH_SERVER_SHUTDOWN_TIMEOUT_SECONDS";
const BIND_VARIABLE: &str = "RUSTYSPLASH_SERVER_BIND";
const PORT_VARIABLE: &str = "RUSTYSPLASH_SERVER_PORT";
const ALLOWED_HOSTS_VARIABLE: &str = "RUSTYSPLASH_SERVER_ALLOWED_HOSTS";
const ENGINE_BINARY_VARIABLE: &str = "RUSTYSPLASH_ENGINE_BINARY";
/// Legacy alias, below RUSTYSPLASH_ENGINE_BINARY and above the YAML file.
const ENGINE_VARIABLE: &str = "RUSTYSPLASH_ENGINE";
const MODEL_VARIABLE: &str = "RUSTYSPLASH_ENGINE_MODEL";
const MAX_CONTEXT_VARIABLE: &str = "RUSTYSPLASH_ENGINE_MAX_CONTEXT";
const PENDING_LIMIT_VARIABLE: &str = "RUSTYSPLASH_ENGINE_PENDING_LIMIT";
const MAX_MEMORY_VARIABLE: &str = "RUSTYSPLASH_ENGINE_MAX_MEMORY";
const EXTRA_ARGS_VARIABLE: &str = "RUSTYSPLASH_ENGINE_EXTRA_ARGS";
const LOG_CONTENT_VARIABLE: &str = "RUSTYSPLASH_PRIVACY_LOG_CONTENT";

/// The flags of `rustysplashd` and `rustysplash serve`. A flag outranks the
/// environment variable its help names, and both outrank the configuration
/// file. [`Config::load`] reads the variables; no flag has a default.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct ServeArgs {
    /// A YAML configuration file. Environment: RUSTYSPLASH_CONFIG.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
    /// Print the resolved settings without starting the service.
    #[arg(long)]
    pub print_config: bool,
    /// Nonempty log level or filter. File: log. Environment: RUSTYSPLASH_LOG.
    #[arg(long, value_name = "FILTER")]
    pub log: Option<String>,
    /// The discovery record and install salt directory. File: home.
    /// Environment: RUSTYSPLASH_HOME.
    #[arg(long, value_name = "DIR")]
    pub home: Option<PathBuf>,
    /// The interface to listen on; only "loopback" is served in this phase.
    /// File: server.bind. Environment: RUSTYSPLASH_SERVER_BIND.
    #[arg(long = "server-bind", visible_alias = "bind", value_name = "BIND")]
    pub bind: Option<String>,
    /// The port to listen on; 0 takes a free one. Default 8080, or 0 with
    /// --sidecar. File: server.port. Environment: RUSTYSPLASH_SERVER_PORT.
    #[arg(long = "server-port", visible_alias = "port", value_name = "PORT")]
    pub port: Option<u16>,
    /// Comma-separated hosts. Include 127.0.0.1 for discovery. Only localhost
    /// and `[::1]` may also be listed. File: server.allowed_hosts (list).
    /// Environment: RUSTYSPLASH_SERVER_ALLOWED_HOSTS.
    #[arg(
        long = "server-allowed-hosts",
        value_name = "HOSTS",
        value_delimiter = ','
    )]
    pub allowed_hosts: Vec<String>,
    /// Positive request body limit in bytes. Default 134217728.
    /// File: server.body_limit_bytes. Environment: RUSTYSPLASH_SERVER_BODY_LIMIT_BYTES.
    #[arg(long = "server-body-limit-bytes", value_name = "BYTES")]
    pub body_limit_bytes: Option<NonZeroUsize>,
    /// Positive request deadline including upload. Default 600 seconds.
    /// File: server.request_timeout_seconds. Environment: RUSTYSPLASH_SERVER_REQUEST_TIMEOUT_SECONDS.
    #[arg(long = "server-request-timeout-seconds", value_name = "SECONDS")]
    pub request_timeout_seconds: Option<NonZeroU32>,
    /// Per-search time limit in microseconds, 1 to 50000. Default 50000.
    /// File: pattern_match_timeout_us. Environment: RUSTYSPLASH_PATTERN_MATCH_TIMEOUT_US.
    #[arg(long, value_name = "MICROSECONDS")]
    pub pattern_match_timeout_us: Option<NonZeroU64>,
    /// CPU budget per schema validation, 1 to 10000000 microseconds. Default 10000000.
    /// File: pattern_cpu_budget_us. Environment: RUSTYSPLASH_PATTERN_CPU_BUDGET_US.
    #[arg(long, value_name = "MICROSECONDS")]
    pub pattern_cpu_budget_us: Option<NonZeroU64>,
    /// Seconds to drain in-flight HTTP requests. Default 5.
    /// File: server.grace_seconds. Environment: RUSTYSPLASH_SERVER_GRACE_SECONDS.
    #[arg(long = "server-grace-seconds", value_name = "SECONDS")]
    pub grace_seconds: Option<u32>,
    /// Total seconds for drain, engine shutdown and cleanup. Default 15.
    /// File: server.shutdown_timeout_seconds.
    /// Environment: RUSTYSPLASH_SERVER_SHUTDOWN_TIMEOUT_SECONDS.
    #[arg(long = "server-shutdown-timeout-seconds", value_name = "SECONDS")]
    pub shutdown_timeout_seconds: Option<NonZeroU32>,
    /// The engine binary; splash.metallib must be beside it. File:
    /// engine.binary. Environment: RUSTYSPLASH_ENGINE_BINARY.
    #[arg(long, value_name = "FILE")]
    pub engine_binary: Option<PathBuf>,
    /// The installed model directory to serve. File: engine.model.
    /// Environment: RUSTYSPLASH_ENGINE_MODEL.
    #[arg(long = "engine-model", visible_alias = "model", value_name = "DIR")]
    pub model: Option<PathBuf>,
    /// The context to serve, in tokens. File: engine.max_context.
    /// Environment: RUSTYSPLASH_ENGINE_MAX_CONTEXT.
    #[arg(
        long = "engine-max-context",
        visible_alias = "max-context",
        value_name = "TOKENS"
    )]
    pub max_context: Option<u32>,
    /// Maximum outstanding requests, at least 1. Default 64. File:
    /// engine.pending_limit. Environment: RUSTYSPLASH_ENGINE_PENDING_LIMIT.
    #[arg(long = "engine-pending-limit", value_name = "REQUESTS")]
    pub pending_limit: Option<NonZeroUsize>,
    /// The memory the engine may use: bytes, or a number with K, M, G or T.
    /// File: engine.max_memory. Environment: RUSTYSPLASH_ENGINE_MAX_MEMORY.
    #[arg(
        long = "engine-max-memory",
        visible_alias = "max-memory",
        value_name = "SIZE",
        value_parser = parse_size
    )]
    pub max_memory: Option<u64>,
    /// A further engine argument; repeat the flag for several. File:
    /// engine.extra_args, a list. Environment: RUSTYSPLASH_ENGINE_EXTRA_ARGS,
    /// the arguments separated by spaces.
    #[arg(
        long = "engine-extra-args",
        visible_alias = "engine-arg",
        value_name = "ARG",
        allow_hyphen_values = true
    )]
    pub engine_args: Vec<String>,
    /// Must be false: prompt and completion content is never logged. File:
    /// privacy.log_content. Environment: RUSTYSPLASH_PRIVACY_LOG_CONTENT.
    #[arg(
        long = "privacy-log-content",
        visible_alias = "log-content",
        value_name = "BOOL"
    )]
    pub log_content: Option<bool>,
}

/// The configuration file. A section whose keys are all commented out reads
/// as YAML null, so each section is optional.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FileConfig {
    home: Option<PathBuf>,
    log: Option<String>,
    pattern_match_timeout_us: Option<NonZeroU64>,
    pattern_cpu_budget_us: Option<NonZeroU64>,
    server: Option<ServerSection>,
    engine: Option<EngineSection>,
    privacy: Option<PrivacySection>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ServerSection {
    bind: Option<String>,
    port: Option<u16>,
    allowed_hosts: Option<Vec<String>>,
    body_limit_bytes: Option<NonZeroUsize>,
    request_timeout_seconds: Option<NonZeroU32>,
    grace_seconds: Option<u32>,
    shutdown_timeout_seconds: Option<NonZeroU32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct EngineSection {
    binary: Option<PathBuf>,
    model: Option<PathBuf>,
    max_context: Option<u32>,
    pending_limit: Option<NonZeroUsize>,
    max_memory: Option<SizeSetting>,
    extra_args: Option<Vec<String>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct PrivacySection {
    log_content: Option<bool>,
}

/// A size in the file: a number of bytes, or text such as `48G`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum SizeSetting {
    Bytes(u64),
    Text(String),
}

/// Why the configuration cannot be served.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The configuration file could not be read.
    #[error("cannot read the configuration file {}: {source}", .path.display())]
    Read {
        /// The file named by `--config` or `RUSTYSPLASH_CONFIG`.
        path: PathBuf,
        /// Why reading failed.
        source: std::io::Error,
    },
    /// The configuration file is not the YAML this server reads.
    #[error("the configuration file {} is not valid YAML for this server", .path.display())]
    Parse {
        /// The file named by `--config` or `RUSTYSPLASH_CONFIG`.
        path: PathBuf,
        /// What the YAML parser refused.
        source: Box<serde_saphyr::Error>,
    },
    /// An environment variable holds a value its setting cannot take.
    #[error("the environment variable {variable} is refused: {reason}")]
    Environment {
        /// The variable's name.
        variable: &'static str,
        /// What is wrong with the value.
        reason: String,
    },
    /// `server.bind` asks for more than loopback.
    #[error(
        "server.bind = \"{value}\" is refused: this phase listens on \"loopback\" only; \
         tailnet binding is added in Phase 5"
    )]
    Bind {
        /// The value that was set.
        value: String,
    },
    /// The list excludes the discovery address or includes a disallowed host.
    #[error(
        "server.allowed_hosts must include 127.0.0.1 for discovery. Only localhost and [::1] may also be listed"
    )]
    AllowedHosts,
    /// An operator tried to raise a schema pattern limit past its ceiling.
    #[error("pattern_match_timeout_us must be 1 to 50000 and pattern_cpu_budget_us 1 to 10000000")]
    PatternLimits,
    /// The resolved log directive is malformed or empty.
    #[error("invalid log filter: use a log level or tracing filter directives")]
    InvalidLog,
    /// Neither a configured directory nor the user's home was available.
    #[error("cannot resolve the RustySplash home: {0}")]
    Home(#[source] splash_core::Error),
    /// `privacy.log_content` is true.
    #[error(
        "privacy.log_content = true is refused: prompt and completion content is never logged"
    )]
    LogContent,
    /// No model directory was named.
    #[error(
        "engine.model is required: name an installed model directory with --engine-model, \
         RUSTYSPLASH_ENGINE_MODEL or engine.model in the configuration file"
    )]
    MissingModel,
    /// `engine.max_memory` in the configuration file is not a size.
    #[error("engine.max_memory is refused: {reason}")]
    Size {
        /// What is wrong with the value.
        reason: String,
    },
}

/// What one source sets. A setting the source leaves alone is `None`.
#[derive(Debug, Default)]
struct Layer {
    log: Option<String>,
    bind: Option<String>,
    port: Option<u16>,
    allowed_hosts: Option<Vec<String>>,
    body_limit_bytes: Option<NonZeroUsize>,
    request_timeout_seconds: Option<NonZeroU32>,
    pattern_match_timeout_us: Option<NonZeroU64>,
    pattern_cpu_budget_us: Option<NonZeroU64>,
    grace_seconds: Option<u32>,
    shutdown_timeout_seconds: Option<NonZeroU32>,
    engine_binary: Option<PathBuf>,
    model: Option<PathBuf>,
    max_context: Option<u32>,
    pending_limit: Option<NonZeroUsize>,
    max_memory_bytes: Option<u64>,
    extra_engine_args: Option<Vec<String>>,
    log_content: Option<bool>,
}

impl Layer {
    /// This layer over `lower`: each setting from here where it is set, else
    /// from `lower`.
    fn over(self, lower: Self) -> Self {
        Self {
            log: self.log.or(lower.log),
            body_limit_bytes: self.body_limit_bytes.or(lower.body_limit_bytes),
            request_timeout_seconds: self.request_timeout_seconds.or(lower.request_timeout_seconds),
            pattern_match_timeout_us: self.pattern_match_timeout_us.or(lower.pattern_match_timeout_us),
            pattern_cpu_budget_us: self.pattern_cpu_budget_us.or(lower.pattern_cpu_budget_us),
            grace_seconds: self.grace_seconds.or(lower.grace_seconds),
            shutdown_timeout_seconds: self
                .shutdown_timeout_seconds
                .or(lower.shutdown_timeout_seconds),
            bind: self.bind.or(lower.bind),
            port: self.port.or(lower.port),
            allowed_hosts: self.allowed_hosts.or(lower.allowed_hosts),
            engine_binary: self.engine_binary.or(lower.engine_binary),
            model: self.model.or(lower.model),
            max_context: self.max_context.or(lower.max_context),
            pending_limit: self.pending_limit.or(lower.pending_limit),
            max_memory_bytes: self.max_memory_bytes.or(lower.max_memory_bytes),
            extra_engine_args: self.extra_engine_args.or(lower.extra_engine_args),
            log_content: self.log_content.or(lower.log_content),
        }
    }

    /// What the flags set.
    fn from_flags(flags: ServeArgs) -> Self {
        Self {
            log: flags.log,
            body_limit_bytes: flags.body_limit_bytes,
            request_timeout_seconds: flags.request_timeout_seconds,
            pattern_match_timeout_us: flags.pattern_match_timeout_us,
            pattern_cpu_budget_us: flags.pattern_cpu_budget_us,
            grace_seconds: flags.grace_seconds,
            shutdown_timeout_seconds: flags.shutdown_timeout_seconds,
            bind: flags.bind.filter(|value| !value.trim().is_empty()),
            port: flags.port,
            allowed_hosts: Some(flags.allowed_hosts).filter(|hosts| !hosts.is_empty()),
            engine_binary: flags.engine_binary.filter(|path| is_set(path)),
            model: flags.model.filter(|path| is_set(path)),
            max_context: flags.max_context,
            pending_limit: flags.pending_limit,
            max_memory_bytes: flags.max_memory,
            extra_engine_args: Some(flags.engine_args).filter(|arguments| !arguments.is_empty()),
            log_content: flags.log_content,
        }
    }

    /// What the `RUSTYSPLASH_` variables set.
    fn from_environment() -> Result<Self, ConfigError> {
        Ok(Self {
            log: std::env::var_os(LOG_VARIABLE)
                .map(|value| value.into_string().map_err(|_| ConfigError::InvalidLog))
                .transpose()?,
            body_limit_bytes: env_parsed(BODY_LIMIT_VARIABLE, parse_number::<NonZeroUsize>)?,
            request_timeout_seconds: env_parsed(REQUEST_TIMEOUT_VARIABLE, parse_number::<NonZeroU32>)?,
            pattern_match_timeout_us: env_parsed(
                PATTERN_MATCH_TIMEOUT_VARIABLE,
                parse_number::<NonZeroU64>,
            )?,
            pattern_cpu_budget_us: env_parsed(PATTERN_CPU_BUDGET_VARIABLE, parse_number::<NonZeroU64>)?,
            grace_seconds: env_parsed(GRACE_VARIABLE, parse_number::<u32>)?,
            shutdown_timeout_seconds: env_parsed(SHUTDOWN_VARIABLE, parse_number::<NonZeroU32>)?,
            bind: env_text(BIND_VARIABLE)?,
            port: env_parsed(PORT_VARIABLE, parse_number::<u16>)?,
            allowed_hosts: env_text(ALLOWED_HOSTS_VARIABLE)?
                .map(|text| text.split(',').map(|name| name.trim().to_owned()).collect()),
            engine_binary: env_path(ENGINE_BINARY_VARIABLE).or_else(|| env_path(ENGINE_VARIABLE)),
            model: env_path(MODEL_VARIABLE),
            max_context: env_parsed(MAX_CONTEXT_VARIABLE, parse_number::<u32>)?,
            pending_limit: env_parsed(PENDING_LIMIT_VARIABLE, parse_number::<NonZeroUsize>)?,
            max_memory_bytes: env_parsed(MAX_MEMORY_VARIABLE, parse_size)?,
            extra_engine_args: env_text(EXTRA_ARGS_VARIABLE)?
                .map(|text| text.split_whitespace().map(str::to_owned).collect()),
            log_content: env_parsed(LOG_CONTENT_VARIABLE, parse_bool)?,
        })
    }

    /// What the configuration file sets.
    fn from_file(file: FileConfig) -> Result<Self, ConfigError> {
        let server = file.server.unwrap_or_default();
        let engine = file.engine.unwrap_or_default();
        let privacy = file.privacy.unwrap_or_default();
        let max_memory_bytes = match engine.max_memory {
            None => None,
            Some(SizeSetting::Bytes(bytes)) => Some(bytes),
            Some(SizeSetting::Text(text)) => {
                Some(parse_size(&text).map_err(|reason| ConfigError::Size { reason })?)
            }
        };
        Ok(Self {
            log: file.log,
            body_limit_bytes: server.body_limit_bytes,
            request_timeout_seconds: server.request_timeout_seconds,
            pattern_match_timeout_us: file.pattern_match_timeout_us,
            pattern_cpu_budget_us: file.pattern_cpu_budget_us,
            grace_seconds: server.grace_seconds,
            shutdown_timeout_seconds: server.shutdown_timeout_seconds,
            bind: server.bind.filter(|value| !value.trim().is_empty()),
            port: server.port,
            allowed_hosts: server.allowed_hosts,
            engine_binary: engine.binary.filter(|path| is_set(path)),
            model: engine.model.filter(|path| is_set(path)),
            max_context: engine.max_context,
            pending_limit: engine.pending_limit,
            max_memory_bytes,
            extra_engine_args: engine.extra_args,
            log_content: privacy.log_content,
        })
    }
}

/// Settings shared by the server and the status client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusConfig {
    /// The directory containing the discovery record.
    pub home: PathBuf,
}

impl StatusConfig {
    /// Resolve the discovery directory without requiring a model.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for an unreadable or malformed file
    /// or a missing home directory.
    pub fn load(config: Option<PathBuf>, home: Option<PathBuf>) -> Result<Self, ConfigError> {
        Self::load_with_file(config, home).map(|(settings, _)| settings)
    }

    fn load_with_file(
        config: Option<PathBuf>,
        home: Option<PathBuf>,
    ) -> Result<(Self, FileConfig), ConfigError> {
        let path = config
            .filter(|path| is_set(path))
            .or_else(|| env_path(CONFIG_VARIABLE));
        let mut file = match path.as_deref() {
            Some(path) => read_file(path)?,
            None => FileConfig::default(),
        };
        let explicit = home
            .filter(|path| is_set(path))
            .or_else(|| env_path(HOME_VARIABLE))
            .or_else(|| file.home.take().filter(|path| is_set(path)));
        let home = splash_core::resolve_home(explicit.as_deref()).map_err(ConfigError::Home)?;
        Ok((Self { home }, file))
    }

    /// Only the discovery home is relevant to the status client.
    #[must_use]
    pub fn effective(&self) -> serde_json::Value {
        serde_json::json!({ "home": self.home.display().to_string() })
    }
}

/// Resolved settings. Only the redacted operator view may be printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Logging filter directives.
    pub log: String,
    /// Largest permitted request body, in bytes.
    pub body_limit_bytes: usize,
    /// Upper bound for a request from upload through generation.
    pub request_timeout: Duration,
    /// Operator ceilings for schema pattern validation.
    pub pattern_limits: PatternLimits,
    /// HTTP drain time within the shutdown budget.
    pub grace_seconds: u32,
    /// Total shutdown budget including forced teardown.
    pub shutdown_timeout_seconds: u32,
    /// The port to listen on; `None` takes the default of the mode
    /// ([`DEFAULT_PORT`], or a free port for a sidecar). The listener is
    /// always on 127.0.0.1.
    pub port: Option<u16>,
    /// Approved loopback HTTP names, including the discovery address 127.0.0.1.
    pub allowed_hosts: AllowedHosts,
    /// The resolved directory for discovery and the install salt.
    pub home: PathBuf,
    /// The engine binary; `None` leaves it to `splash-core`.
    pub engine_binary: Option<PathBuf>,
    /// The installed model directory.
    pub model: PathBuf,
    /// The context to serve, in tokens; `None` lets the engine plan it.
    pub max_context: Option<u32>,
    /// Limit on outstanding requests admitted by the managed engine.
    pub pending_limit: NonZeroUsize,
    /// The engine's memory budget in bytes; `None` lets the engine plan it.
    pub max_memory_bytes: Option<u64>,
    /// Further engine arguments.
    pub extra_engine_args: Vec<String>,
}

impl Config {
    /// Resolves the configuration in one place. Lowest to highest: built-in
    /// defaults, the YAML file that `--config` or `RUSTYSPLASH_CONFIG` names, the
    /// `RUSTYSPLASH_` environment variables, the flags.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for a file that cannot be read or parsed or holds a
    /// key this server does not know, an environment variable whose value
    /// cannot be read, a bind other than `loopback`, invalid allowed hosts,
    /// `log_content` set to true, an invalid log filter, a missing model
    /// directory, out-of-range pattern limits and a memory size that cannot be read.
    pub fn load(args: ServeArgs) -> Result<Self, ConfigError> {
        Self::load_with_filter(args).map(|(config, _)| config)
    }

    /// Validate once, including when the caller only prints the configuration.
    pub(crate) fn load_with_filter(
        mut args: ServeArgs,
    ) -> Result<(Self, EnvFilter), ConfigError> {
        let (discovery, file) =
            StatusConfig::load_with_file(args.config.take(), args.home.take())?;
        let flags = Layer::from_flags(args);
        let file = Layer::from_file(file)?;
        let resolved = flags.over(Layer::from_environment()?).over(file);

        if let Some(value) = resolved.bind.filter(|value| value != LOOPBACK) {
            return Err(ConfigError::Bind { value });
        }
        if resolved.log_content == Some(true) {
            return Err(ConfigError::LogContent);
        }
        let log = resolved.log.unwrap_or_else(|| "info".to_owned());
        if log.split(',').all(|directive| directive.trim().is_empty()) {
            return Err(ConfigError::InvalidLog);
        }
        let filter = EnvFilter::try_new(log.trim()).map_err(|_| ConfigError::InvalidLog)?;
        let defaults = PatternLimits::default();
        let pattern_limits = PatternLimits::new(
            resolved.pattern_match_timeout_us.map_or(defaults.match_timeout_us(), NonZeroU64::get),
            resolved.pattern_cpu_budget_us.map_or(defaults.cpu_budget_us(), NonZeroU64::get),
        )
        .map_err(|_| ConfigError::PatternLimits)?;
        let config = Self {
            log,
            body_limit_bytes: resolved
                .body_limit_bytes
                .map_or(splash_api::DEFAULT_BODY_LIMIT_BYTES, NonZeroUsize::get),
            request_timeout: resolved.request_timeout_seconds.map_or(
                splash_api::DEFAULT_REQUEST_TIMEOUT,
                |seconds| Duration::from_secs(u64::from(seconds.get())),
            ),
            pattern_limits,
            grace_seconds: resolved.grace_seconds.unwrap_or(5),
            shutdown_timeout_seconds: resolved.shutdown_timeout_seconds.map_or(15, NonZeroU32::get),
            port: resolved.port,
            allowed_hosts: match resolved.allowed_hosts {
                Some(names) => AllowedHosts::from_names(names).ok_or(ConfigError::AllowedHosts)?,
                None => AllowedHosts::default(),
            },
            home: discovery.home,
            engine_binary: resolved.engine_binary,
            model: resolved.model.ok_or(ConfigError::MissingModel)?,
            max_context: resolved.max_context,
            pending_limit: resolved
                .pending_limit
                .unwrap_or(splash_core::DEFAULT_PENDING_LIMIT),
            max_memory_bytes: resolved.max_memory_bytes,
            extra_engine_args: resolved.extra_engine_args.unwrap_or_default(),
        };
        Ok((config, filter))
    }

    pub(crate) fn listen_port(&self, sidecar: bool) -> u16 {
        self.port.unwrap_or(if sidecar { 0 } else { DEFAULT_PORT })
    }

    pub(crate) fn api_config(&self) -> ApiConfig {
        ApiConfig {
            allowed_hosts: self.allowed_hosts.clone(),
            body_limit_bytes: self.body_limit_bytes,
            request_timeout: self.request_timeout,
        }
    }

    /// Operator view with derived HTTP limits and redacted arguments and filters.
    #[must_use]
    pub fn effective(&self, sidecar: bool) -> serde_json::Value {
        let log = match self.log.as_str() {
            "off" | "error" | "warn" | "info" | "debug" | "trace" => self.log.as_str(),
            _ => "<custom filter redacted>",
        };
        serde_json::json!({
            "sidecar": sidecar,
            "home": self.home.display().to_string(),
            "log": log,
            "pattern_match_timeout_us": self.pattern_limits.match_timeout_us(),
            "pattern_cpu_budget_us": self.pattern_limits.cpu_budget_us(),
            "ingress": {
                "aggregate_limit_bytes": self.api_config().aggregate_limit_bytes(),
                "generation_slots": ApiConfig::GENERATION_SLOTS,
                "connection_slots": ApiConfig::CONNECTION_SLOTS,
                "io_idle_seconds": ApiConfig::IO_IDLE.as_secs(),
                "upload_bytes_per_second": ApiConfig::UPLOAD_BYTES_PER_SECOND,
            },
            "server": {
                "bind": LOOPBACK,
                "port": self.listen_port(sidecar),
                "allowed_hosts": self.allowed_hosts.names(),
                "body_limit_bytes": self.body_limit_bytes,
                "request_timeout_seconds": self.request_timeout.as_secs(),
                "grace_seconds": self.grace_seconds,
                "shutdown_timeout_seconds": self.shutdown_timeout_seconds,
            },
            "engine": {
                "binary": self.engine_binary.as_deref().map(|path| path.display().to_string()),
                "model": self.model.display().to_string(),
                "max_context": self.max_context,
                "pending_limit": self.pending_limit.get(),
                "max_memory": self.max_memory_bytes,
                "extra_args_count": self.extra_engine_args.len(),
            },
            "privacy": { "log_content": false },
        })
    }
}

/// Whether a path names something: an empty flag or key sets nothing.
fn is_set(path: &Path) -> bool {
    !path.as_os_str().is_empty()
}

/// The variable's value where it is set to something: a variable that is set
/// but empty sets nothing.
fn env_os(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// The variable's value as a path.
fn env_path(name: &str) -> Option<PathBuf> {
    env_os(name).map(PathBuf::from)
}

/// The variable's value as text without the space around it; a value of
/// spaces alone sets nothing.
fn env_text(name: &'static str) -> Result<Option<String>, ConfigError> {
    let Some(value) = env_os(name) else {
        return Ok(None);
    };
    let text = value.into_string().map_err(|_| ConfigError::Environment {
        variable: name,
        reason: "the value is not UTF-8 text".to_owned(),
    })?;
    let trimmed = text.trim();
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

/// The variable's value read by `parse`.
fn env_parsed<T>(
    name: &'static str,
    parse: impl FnOnce(&str) -> Result<T, String>,
) -> Result<Option<T>, ConfigError> {
    env_text(name)?
        .map(|text| {
            parse(&text).map_err(|reason| ConfigError::Environment {
                variable: name,
                reason,
            })
        })
        .transpose()
}

fn parse_number<T>(text: &str) -> Result<T, String>
where
    T: FromStr,
    T::Err: std::fmt::Display,
{
    text.parse::<T>()
        .map_err(|error| format!("\"{text}\" is not a number this setting takes: {error}"))
}

fn parse_bool(text: &str) -> Result<bool, String> {
    match text.to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(format!("\"{text}\" is neither true nor false")),
    }
}

/// Reads the YAML file at `path`. A file of blank lines and comments alone
/// sets nothing.
fn read_file(path: &Path) -> Result<FileConfig, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    if is_blank(&text) {
        return Ok(FileConfig::default());
    }
    serde_saphyr::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source: Box::new(source),
    })
}

/// Whether YAML text holds no document: only blank lines and comments.
fn is_blank(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .all(|line| line.is_empty() || line.starts_with('#'))
}

/// A size: a number of bytes, or a number followed by K, M, G or T (powers
/// of 1024), with an optional `B` or `iB`.
fn parse_size(text: &str) -> Result<u64, String> {
    let trimmed = text.trim();
    let digits_end = trimmed
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(trimmed.len());
    let (digits, suffix) = trimmed.split_at(digits_end);
    let number: u64 = digits
        .parse()
        .map_err(|_| format!("\"{trimmed}\" does not start with a whole number"))?;
    let shift = match suffix.trim().to_ascii_uppercase().as_str() {
        "" | "B" => 0,
        "K" | "KB" | "KIB" => 10,
        "M" | "MB" | "MIB" => 20,
        "G" | "GB" | "GIB" => 30,
        "T" | "TB" | "TIB" => 40,
        _ => return Err(format!("\"{trimmed}\" ends in a unit other than K, M, G or T")),
    };
    number
        .checked_mul(1_u64 << shift)
        .ok_or_else(|| format!("\"{trimmed}\" is more bytes than a 64-bit number holds"))
}
