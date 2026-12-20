//! Managed mode: the engine as a child of this process, with the chat layer
//! beside it.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::future::BoxFuture;
use serde_json::Value;
use splash_chat::ModelFiles;
use splash_engine::{
    Engine, EngineConfig, EngineState, GenerationRequest, Priority, ProcessEngine, ReadyInfo,
};
use tokio::sync::watch;

use crate::discovery::{self, Record};
use crate::error::Error;
use crate::generate::{
    chat_request_error, chat_start_error, engine_error, engine_start_error, pump,
    to_chat_request, to_engine_sampling,
};
use crate::home::blocking;
use crate::locate;
use crate::salt;
use crate::splash::Backend;
use crate::status::{LifecycleState, Status};
use crate::stream::ChatStream;
use crate::types::{ChatRequest, EngineMode};

/// What a managed start needs.
pub(crate) struct ManagedSettings {
    /// The model directory the engine serves.
    pub(crate) model_dir: PathBuf,
    /// The served model's id.
    pub(crate) model_id: String,
    /// An explicit engine binary, where the host named one.
    pub(crate) engine_binary: Option<PathBuf>,
    /// Context in tokens; `None` lets the engine plan it.
    pub(crate) max_context: Option<u32>,
    /// Memory budget in bytes; `None` lets the engine plan it.
    pub(crate) max_memory_bytes: Option<u64>,
    /// Further engine arguments.
    pub(crate) extra_engine_args: Vec<String>,
    /// The RustySplash home directory.
    pub(crate) home: PathBuf,
}

/// The engine this process owns.
pub(crate) struct ManagedBackend {
    engine: ProcessEngine,
    state: watch::Receiver<EngineState>,
    model: Arc<ModelFiles>,
    model_id: String,
    salt: u128,
    home: PathBuf,
    /// The discovery record this process wrote; `None` once it is removed.
    record: Mutex<Option<Record>>,
}

/// What is found and loaded before the engine is spawned.
struct Prepared {
    binary: PathBuf,
    model: ModelFiles,
    salt: u128,
}

fn prepare(
    home: &Path,
    model_dir: &Path,
    engine_binary: Option<&Path>,
) -> Result<Prepared, Error> {
    let binary = locate::engine_binary(engine_binary)?;
    let model = ModelFiles::load(model_dir).map_err(|error| chat_start_error(&error))?;
    let salt = salt::load_or_create(home)?;
    Ok(Prepared {
        binary,
        model,
        salt,
    })
}

impl ManagedBackend {
    /// Finds the engine, loads the model's chat files, starts the engine,
    /// checks the tokenizer against it and writes the discovery record.
    pub(crate) async fn start(settings: ManagedSettings) -> Result<Self, Error> {
        let prepared = {
            let home = settings.home.clone();
            let model_dir = settings.model_dir.clone();
            let engine_binary = settings.engine_binary.clone();
            blocking(move || prepare(&home, &model_dir, engine_binary.as_deref())).await??
        };
        let mut config = EngineConfig::new(prepared.binary, settings.model_dir);
        config.max_context = settings.max_context;
        config.max_memory_bytes = settings.max_memory_bytes;
        config.extra_args = settings.extra_engine_args;
        let engine = ProcessEngine::start(config)
            .await
            .map_err(|error| engine_start_error(&error))?;
        let info = match checked_ready(&engine, &prepared.model) {
            Ok(info) => info,
            Err(error) => {
                engine.shutdown().await;
                return Err(error);
            }
        };
        let record = Record::for_this_process(&settings.model_id);
        if let Err(error) = write_record(settings.home.clone(), record.clone()).await {
            engine.shutdown().await;
            return Err(error);
        }
        tracing::info!(
            engine_pid = info.pid,
            lanes = info.lanes,
            max_context_tokens = info.max_context_tokens,
            "managed engine ready"
        );
        Ok(Self {
            state: engine.subscribe(),
            engine,
            model: Arc::new(prepared.model),
            model_id: settings.model_id,
            salt: prepared.salt,
            home: settings.home,
            record: Mutex::new(Some(record)),
        })
    }

    fn record(&self) -> MutexGuard<'_, Option<Record>> {
        // The slot holds plain data; a poisoned lock is taken as it is.
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The context the engine serves now, or why it takes no request.
    fn ready_context(&self) -> Result<u32, Error> {
        match &*self.state.borrow() {
            EngineState::Ready(info) => Ok(info.max_context_tokens),
            EngineState::Starting { .. } => Err(Error::NotReady),
            EngineState::Recovering { retry_in, .. } => Err(Error::EngineRecovering {
                retry_after_seconds: retry_seconds(*retry_in),
            }),
            EngineState::Failed { reason } => Err(Error::EngineFailed {
                reason: reason.clone(),
            }),
            EngineState::Stopped => Err(Error::Stopped),
        }
    }

    /// The status the supervisor's published state gives, before the engine
    /// itself is asked.
    fn published_status(&self) -> Status {
        let state = self.state.borrow();
        let ready = match &*state {
            EngineState::Ready(info) => Some(info),
            _ => None,
        };
        Status {
            state: lifecycle(&state),
            mode: EngineMode::Managed,
            model_id: self.model_id.clone(),
            engine_pid: ready.map(|info| info.pid),
            lanes: ready.map(|info| info.lanes),
            max_context_tokens: ready.map(|info| info.max_context_tokens),
            active_requests: None,
            retry_after_seconds: match &*state {
                EngineState::Recovering { retry_in, .. } => Some(retry_seconds(*retry_in)),
                _ => None,
            },
            engine: None,
        }
    }
}

/// Writes `record` as the discovery record of `home`, on the blocking pool.
async fn write_record(home: PathBuf, record: Record) -> Result<(), Error> {
    blocking(move || discovery::write(&home, &record)).await?
}

/// The engine's Ready values, once the tokenizer is known to fit them.
fn checked_ready(engine: &ProcessEngine, model: &ModelFiles) -> Result<ReadyInfo, Error> {
    let info = match engine.state() {
        EngineState::Ready(info) => info,
        other => {
            return Err(Error::Start {
                message: format!("the engine was {} right after its start", other.name()),
            });
        }
    };
    model
        .check_against_engine(info.vocabulary_size, &info.stop_tokens)
        .map_err(|error| chat_start_error(&error))?;
    Ok(info)
}

fn lifecycle(state: &EngineState) -> LifecycleState {
    match state {
        EngineState::Starting { .. } => LifecycleState::Starting,
        EngineState::Ready(_) => LifecycleState::Ready,
        EngineState::Recovering { .. } => LifecycleState::Recovering,
        EngineState::Failed { .. } => LifecycleState::Failed,
        EngineState::Stopped => LifecycleState::Stopped,
    }
}

/// A backoff as whole seconds, rounded up and at least one.
fn retry_seconds(retry_in: Duration) -> u32 {
    let seconds = retry_in.as_secs() + u64::from(retry_in.subsec_nanos() > 0);
    u32::try_from(seconds.max(1)).unwrap_or(u32::MAX)
}

/// The address other hosts on this Mac reach a server at: a loopback address
/// as it is, an unspecified one as loopback with the same port.
fn loopback_form(address: SocketAddr) -> Result<SocketAddr, Error> {
    let ip = address.ip();
    if ip.is_loopback() {
        return Ok(address);
    }
    if ip.is_unspecified() {
        let loopback = match ip {
            IpAddr::V4(_) => IpAddr::V4(Ipv4Addr::LOCALHOST),
            IpAddr::V6(_) => IpAddr::V6(Ipv6Addr::LOCALHOST),
        };
        return Ok(SocketAddr::new(loopback, address.port()));
    }
    Err(Error::InvalidRequest {
        field: "address".to_owned(),
        message: "the discovery record takes a loopback or unspecified address only".to_owned(),
    })
}

impl Backend for ManagedBackend {
    fn mode(&self) -> EngineMode {
        EngineMode::Managed
    }

    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn is_ready(&self) -> bool {
        matches!(&*self.state.borrow(), EngineState::Ready(_))
    }

    fn chat_stream(
        &self,
        request: ChatRequest,
        deadline: Duration,
    ) -> BoxFuture<'_, Result<ChatStream, Error>> {
        Box::pin(async move {
            let max_context_tokens = self.ready_context()?;
            let model = Arc::clone(&self.model);
            let chat_request = to_chat_request(request);
            let prepared = blocking(move || model.prepare(&chat_request))
                .await?
                .map_err(chat_request_error)?;
            let max_output_tokens = prepared
                .output_budget(max_context_tokens)
                .map_err(chat_request_error)?;
            let prompt_tokens = prepared.tokens.len();
            let generation = GenerationRequest {
                prompt_tokens: prepared.tokens,
                max_output_tokens,
                sampling: to_engine_sampling(prepared.sampling),
                seed: prepared.sampling.seed,
                generation_prompt_tokens: prepared.generation_prompt_tokens,
                head_tokens: prepared.head_tokens,
                cache_salt: self.salt,
                deadline,
                priority: Priority::Normal,
            };
            let stream = self.engine.submit(generation).await.map_err(engine_error)?;
            tracing::debug!(
                request_id = stream.request_id(),
                prompt_tokens,
                max_output_tokens,
                "request submitted"
            );
            let (sender, events) = ChatStream::channel();
            // The stream owns the task through the channel: it ends at the
            // request's last event or when the stream is dropped.
            tokio::spawn(pump(stream, self.model.stream_decoder(), sender));
            Ok(events)
        })
    }

    fn status(&self) -> BoxFuture<'_, Result<Status, Error>> {
        Box::pin(async move {
            let mut status = self.published_status();
            if status.state != LifecycleState::Ready {
                return Ok(status);
            }
            match self.engine.status().await {
                Ok(document) => {
                    status.active_requests = document
                        .view()
                        .active_requests
                        .as_ref()
                        .and_then(Value::as_array)
                        .map(|requests| u32::try_from(requests.len()).unwrap_or(u32::MAX));
                    status.engine = serde_json::from_slice(document.raw_json()).ok();
                }
                Err(error) => {
                    // The engine left Ready between the two reads; say what it is now.
                    tracing::debug!(error = %error, "the engine did not answer a status request");
                    status = self.published_status();
                }
            }
            Ok(status)
        })
    }

    fn release_memory(&self) -> BoxFuture<'_, Result<(), Error>> {
        Box::pin(async move { self.engine.release_memory().await.map_err(engine_error) })
    }

    fn publish_address(&self, address: SocketAddr) -> BoxFuture<'_, Result<(), Error>> {
        Box::pin(async move {
            let advertised = loopback_form(address)?;
            let updated = {
                let mut slot = self.record();
                let Some(record) = slot.as_mut() else {
                    return Err(Error::Stopped);
                };
                record.address = Some(advertised.to_string());
                record.clone()
            };
            write_record(self.home.clone(), updated).await?;
            tracing::info!(port = advertised.port(), "listening address published");
            Ok(())
        })
    }

    fn shutdown(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            self.engine.shutdown().await;
            let written = self.record().take();
            if let Some(record) = written {
                let home = self.home.clone();
                // A failure leaves a record whose process ends soon and is then stale.
                let _ = blocking(move || discovery::remove_if_owned(&home, &record)).await;
            }
            tracing::info!("managed engine stopped");
        })
    }
}

impl Drop for ManagedBackend {
    /// Removes the discovery record where shutdown did not. The engine field
    /// drops after this and stops the engine.
    fn drop(&mut self) {
        let written = self
            .record
            .get_mut()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(record) = written {
            discovery::remove_if_owned(&self.home, &record);
        }
    }
}
