//! One foreground daemon and one private installation per live exercise.
//! Await the whole scope, including on a failed observation. Bound individual
//! operations inside the callback so cancellation never skips the final join.

mod http;
mod installation;

use std::net::{Ipv4Addr, SocketAddr};
use std::num::{NonZeroU32, NonZeroU64, NonZeroUsize};
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures::FutureExt;
use rustysplashd::{Config, ServeArgs, run_observed};
use serde_json::Value;
use splash_features::fixtures;
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, spawn_blocking};

use super::observe::Observer;
use super::{Context, Fault, Result, sha256};
pub use http::{Event, Stream, Wire};
pub use installation::{Home, observe_engine, with_home};

/// Only operator settings that vary across the adopted cases.
#[derive(Clone, Copy, Default)]
pub struct Profile {
    pub body_limit_bytes: Option<NonZeroUsize>,
    pub request_timeout_seconds: Option<NonZeroU32>,
    pub pattern_match_timeout_us: Option<NonZeroU64>,
    pub pattern_cpu_budget_us: Option<NonZeroU64>,
    pub pending_limit: Option<NonZeroUsize>,
}

impl Profile {
    fn config(self, home: &Home) -> Result<(Config, [u8; 32])> {
        // Do not change this process's environment or silently adopt another
        // installation's file, arguments, listener settings or pattern budget.
        if std::env::vars_os().any(|(key, _)| key.as_encoded_bytes().starts_with(b"RUSTYSPLASH_")) {
            return Err(Fault::Blocked("inherited daemon configuration"));
        }
        let config = Config::load(ServeArgs {
            home: Some(home.path.clone()),
            port: Some(0),
            model: Some(fixtures::model_dir()),
            engine_binary: Some(fixtures::engine_binary()),
            body_limit_bytes: self.body_limit_bytes,
            request_timeout_seconds: self.request_timeout_seconds,
            pattern_match_timeout_us: self.pattern_match_timeout_us,
            pattern_cpu_budget_us: self.pattern_cpu_budget_us,
            pending_limit: self.pending_limit,
            ..ServeArgs::default()
        })
        .map_err(|_| Fault::Fail("daemon configuration rejected"))?;
        let effective = config.effective(false);
        let number = |path: &str| effective.pointer(path).and_then(Value::as_u64);
        if config.home != home.path
            || config.model != fixtures::model_dir()
            || config.engine_binary.as_ref() != Some(&fixtures::engine_binary())
            || !config.extra_engine_args.is_empty()
            || effective.pointer("/server/bind").and_then(Value::as_str) != Some("loopback")
            || effective.pointer("/privacy/log_content").and_then(Value::as_bool) != Some(false)
            || number("/server/port") != Some(0)
            || number("/server/body_limit_bytes")
                != Some(self.body_limit_bytes.map_or(128 << 20, NonZeroUsize::get) as u64)
            || number("/server/request_timeout_seconds")
                != Some(u64::from(self.request_timeout_seconds.map_or(600, NonZeroU32::get)))
            || number("/pattern_match_timeout_us")
                != Some(self.pattern_match_timeout_us.map_or(50_000, NonZeroU64::get))
            || number("/pattern_cpu_budget_us")
                != Some(self.pattern_cpu_budget_us.map_or(10_000_000, NonZeroU64::get))
            || number("/engine/pending_limit")
                != Some(self.pending_limit.map_or(64, NonZeroUsize::get) as u64)
        {
            return Err(Fault::Fail("unexpected effective daemon settings"));
        }
        let bytes = serde_json::to_vec(&effective)
            .map_err(|_| Fault::Blocked("effective configuration unavailable"))?;
        Ok((config, sha256(&bytes)))
    }
}

pub struct Live<'a> {
    pub home: &'a Home,
    pub addr: SocketAddr,
    pub observer: Arc<Observer>,
    pub effective_sha256: [u8; 32],
    /// ID from the single anonymous discovery request.
    pub model: String,
    pub discovery: Wire,
    /// Initial native PID. Observe a replacement separately after engine loss.
    pub engine: u32,
    client: reqwest::Client,
}

pub async fn with_daemon<T>(
    context: &Context,
    observer: Arc<Observer>,
    run: impl AsyncFnOnce(&Live<'_>) -> Result<T>,
) -> Result<T> {
    with_profile(context, observer, Profile::default(), run).await
}

pub async fn with_profile<T>(
    context: &Context,
    observer: Arc<Observer>,
    profile: Profile,
    run: impl AsyncFnOnce(&Live<'_>) -> Result<T>,
) -> Result<T> {
    with_home(context, async move |home| {
        in_home(context, home, observer, profile, run).await
    }).await
}

/// Use inside with_home when an observer owns a temporary fixture listener.
/// Create and drop the observer between the home's two isolation checks.
pub async fn in_home<T>(
    context: &Context,
    home: &Home,
    observer: Arc<Observer>,
    profile: Profile,
    run: impl AsyncFnOnce(&Live<'_>) -> Result<T>,
) -> Result<T> {
    let reference = context.fixtures.json("wire.json")?;
    let expected = reference.pointer("/discovery/data/0/id").and_then(Value::as_str)
        .ok_or(Fault::Blocked("missing discovery fixture"))?;
    {
        let (config, effective_sha256) = profile.config(home)?;
        let (stop, shutdown) = oneshot::channel();
        let daemon = tokio::spawn(run_observed(config, observer.clone(), async move {
            let _ = shutdown.await;
        }));
        let outcome = AssertUnwindSafe(async {
            let addr = wait_for_publication(&daemon, &observer, home, expected).await?;
            let client = http::client()?;
            let discovery = http::get(&client, addr, "/v1/models").await?;
            let list = discovery.json()?;
            let model = list.pointer("/data/0/id").and_then(Value::as_str)
                .ok_or(Fault::Fail("missing model"))?;
            if discovery.status != 200
                || list.get("object").and_then(Value::as_str) != Some("list")
                || list.get("data").and_then(Value::as_array).map(Vec::len) != Some(1)
                || model != expected
            {
                return Err(Fault::Fail("wrong anonymous model discovery"));
            }
            let status = http::get(&client, addr, "/status").await?.success_json()?;
            let engine = ready_engine(&status, model)?;
            observe_engine(engine).await?;
            let service = Live {
                home, addr, observer: observer.clone(), effective_sha256,
                model: model.to_owned(), discovery, engine, client,
            };
            run(&service).await
        }).catch_unwind().await;

        // Never abort the daemon on an assertion, unwind or expired startup.
        // Its own shutdown budget covers drain, force, reap and publication.
        let requested = stop.send(()).is_ok();
        let stopped = daemon.await;
        let released = observer.ensure_released();
        if !requested || !matches!(stopped, Ok(Ok(()))) {
            return Err(Fault::Fail("daemon startup, premature exit or shutdown failure"));
        }
        released?;
        outcome.map_err(|_| Fault::Fail("interrupted live exercise"))?
    }
}

fn ready_engine(status: &Value, expected: &str) -> Result<u32> {
    if status.get("state").and_then(Value::as_str) != Some("ready")
        || status.get("mode").and_then(Value::as_str) != Some("managed")
        || status.get("model_id").and_then(Value::as_str) != Some(expected)
    {
        return Err(Fault::Fail("incorrect live owner status"));
    }
    status.get("engine_pid").and_then(Value::as_u64)
        .and_then(|pid| u32::try_from(pid).ok()).filter(|pid| *pid > 1)
        .ok_or(Fault::Fail("missing live engine PID"))
}

async fn wait_for_publication(
    daemon: &JoinHandle<std::result::Result<(), rustysplashd::ServeError>>,
    observer: &Observer,
    home: &Home,
    expected: &str,
) -> Result<SocketAddr> {
    // The listener exists while loading. Wait only on the private publication
    // barrier, never resubmit a request or try an alternative address.
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(600) && !daemon.is_finished() {
        if let Some(addr) = observer.listening_addr() {
            if addr.ip() != Ipv4Addr::LOCALHOST || addr.port() == 0 {
                return Err(Fault::Fail("unexpected daemon listener"));
            }
            let record = home.path.join("engine.json");
            let publication = spawn_blocking(move || installation::publication(&record))
                .await.map_err(|_| Fault::Blocked("discovery reader unavailable"))??;
            if let Some(published) = publication
                && let Some(address) = published.get("address").and_then(Value::as_str)
            {
                if address != addr.to_string()
                    || published.get("pid").and_then(Value::as_u64) != Some(u64::from(std::process::id()))
                    || published.get("model_id").and_then(Value::as_str) != Some(expected)
                {
                    return Err(Fault::Fail("wrong discovery owner"));
                }
                return Ok(addr);
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(Fault::Fail("no live daemon publication"))
}
