//! HOST-1, host-chat, binding 4 (87ecfa1a). Compare each host to its own
//! native request, never to another run's generated IDs, prose or durations.
mod failures;
mod pressure;
mod transport;
mod turns;

use std::num::{NonZeroU32, NonZeroUsize};
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Instant;

use futures::FutureExt;
use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::{ChatRequest, EngineMode, FrameType, LifecycleState, Message, Splash};
use splash_features::fixtures;

use super::live::{self, Home, Live, Profile};
use super::observe::{Observer, Request};
use super::{Checks, Context, Fault, Observation, Result, sha256};

const BUSY: &str = "lost typed EngineBusy";
const SALT: &str = "substituted server salt";
const PRIORITY: &str = "raised priority";
const MEDIA: &str = "dropped attached media";
const USAGE: &str = "wrong host usage";
const DEADLINE: &str = "deadline restarted after setup";
const INPUT: Fault = Fault::Blocked("missing host reference");
const RECORD: Fault = Fault::Blocked("incomplete host observation");
const WRONG: Fault = Fault::Fail("wrong public chat outcome");
const OWNER: Fault = Fault::Fail("wrong engine owner or lifecycle");
const SERVICE_SECONDS: u32 = 60;

fn num(row: &Value, key: &str) -> Result<u64> {
    row.get(key).and_then(Value::as_u64).ok_or(RECORD)
}

fn flag(row: &Value, key: &str) -> bool {
    row.get(key).and_then(Value::as_bool) == Some(true)
}

fn text<'a>(row: &'a Value, path: &str) -> Result<&'a str> {
    row.pointer(path).and_then(Value::as_str).ok_or(INPUT)
}

fn put(row: &mut Value, key: &str, value: Value) -> Result<()> {
    row.as_object_mut().ok_or(RECORD)?.insert(key.into(), value);
    Ok(())
}

struct Host<'a> {
    api: Splash,
    observer: Arc<Observer>,
    live: Option<&'a Live<'a>>,
    effective: [u8; 32],
}

impl Host<'_> {
    fn bind(&self, id: &str, request: ChatRequest) -> ChatRequest {
        request.with_observer(self.observer.host(id))
    }

    fn seed(&self, ctx: &Context) -> Result<Value> {
        let input = ctx.fixtures.json("limits-host.json")?;
        let body: Value = serde_json::from_str(text(&input, "/body")?).map_err(|_| INPUT)?;
        if text(&body, "/model")? != self.api.model_id() {
            return Err(OWNER);
        }
        Ok(body)
    }

    fn prompt(&self, ctx: &Context, long: bool) -> Result<ChatRequest> {
        let body = self.seed(ctx)?;
        let message = text(&body, "/messages/0/content")?;
        let mut request = ChatRequest::new(vec![Message::user(message)]);
        request.model = Some(self.api.model_id().to_owned());
        request.sampling.temperature = Some(0.0);
        request.thinking.enable_thinking = Some(false);
        request.ignore_eos = long;
        Ok(request)
    }

    // Attach assigns a second, private ID. Attribute only an isolated
    // admission in the public invocation window, never the last global frame.
    fn request(&self, id: &str, start: Instant, end: Instant) -> Result<Request> {
        let snapshot = self.observer.snapshot()?;
        let local = snapshot.request(id)?;
        let owner = if self.live.is_some() {
            snapshot.request(snapshot.request_id_between(start, end)?)?
        } else {
            local
        };
        Ok(owner.clone())
    }

    async fn owner(&self) -> Result<u32> {
        let status = self.api.status().await.map_err(|_| OWNER)?;
        let pid = status.engine_pid.ok_or(OWNER)?;
        let mode = if self.live.is_some() { EngineMode::Attach } else { EngineMode::Managed };
        if self.api.mode() != mode || status.mode != EngineMode::Managed
            || status.state != LifecycleState::Ready || status.model_id != self.api.model_id()
            || self.live.is_some_and(|service| service.engine != pid)
        {
            return Err(OWNER);
        }
        live::observe_engine(pid).await?;
        Ok(pid)
    }

    fn authority(observer: &Observer, salt: u128) -> Result<Value> {
        let snapshot = observer.snapshot()?;
        let mut normal = true;
        let mut installation = salt != 0;
        let mut peak_bytes = 0;
        let mut peak_slots = 0;
        let mut frames = 0;
        for request in snapshot.requests.values() {
            for event in &request.admission {
                match event.state {
                    AdmissionState::Acquired { slots } => peak_slots = peak_slots.max(*slots),
                    AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                        peak_bytes = peak_bytes.max(*total);
                    }
                    _ => {}
                }
            }
            for frame in request.frames.iter().filter(|frame| frame.kind == FrameType::Request) {
                let payload = frame.payload()?;
                normal &= payload.get(8) == Some(&1);
                installation &= payload.get(86..102) == Some(salt.to_le_bytes().as_slice());
                frames += 1;
            }
        }
        Ok(json!({
            "normal":normal, "installation":installation, "frames":frames,
            "peak_slots":peak_slots, "peak_bytes":peak_bytes
        }))
    }

    async fn run(&self, ctx: &Context, row: &mut Value) -> Result<()> {
        let engine = self.owner().await?;
        put(row, "effective_sha256", json!(self.effective))?;
        put(row, "attached", json!(self.live.is_some()))?;
        turns::collect(ctx, self, row).await?;
        put(row, "pressure", pressure::busy(ctx, self).await?)?;
        put(row, "clock", pressure::deadline(ctx, self).await?)?;
        if let Some(service) = self.live {
            put(row, "edge", failures::edge(ctx, self, service).await?)?;
        }
        put(row, "native", failures::native(ctx, self, engine).await?)?;
        if self.owner().await? != engine {
            return Err(OWNER);
        }
        Ok(())
    }
}

async fn exercise(
    ctx: &Context, home: &Home, service: Option<&Live<'_>>, row: &mut Value,
) -> Result<()> {
    let builder = Splash::builder().home(home.path.clone());
    let single = NonZeroUsize::MIN;
    let (builder, observer, effective) = if let Some(owner) = service {
        (builder.mode(EngineMode::Attach), owner.observer.clone(), owner.effective_sha256)
    } else {
        let config = json!({
            "home":home.path, "model":fixtures::model_dir(), "binary":fixtures::engine_binary(),
            "pending_limit":single, "exclusive":true, "mode":"managed"
        });
        let digest = sha256(&serde_json::to_vec(&config).map_err(|_| INPUT)?);
        let managed = builder.mode(EngineMode::Managed).exclusive_engine(true)
            .model_dir(fixtures::model_dir()).engine_binary(fixtures::engine_binary())
            .pending_limit(single);
        (managed, Observer::new(), digest)
    };
    let host = Host { api: builder.build().await.map_err(|_| OWNER)?, observer, effective, live: service };
    let outcome = AssertUnwindSafe(host.run(ctx, row)).catch_unwind().await;
    let shutdown = host.api.try_shutdown().await;
    let detached = !host.api.is_ready();
    let seed = host.seed(ctx);
    let observer = host.observer.clone();
    drop(host.api);
    shutdown.map_err(|_| OWNER)?;
    if !detached {
        return Err(OWNER);
    }
    if matches!(outcome, Ok(Ok(()))) && let Some(owner) = service {
        let answer = owner.chat(&seed?).await?;
        let value = answer.success_json()?;
        let snapshot = observer.snapshot()?;
        let request = snapshot.request(&answer.request_id(&snapshot)?)?;
        if request.done()?.reason != 0 || text(&value, "/choices/0/message/content")?.trim().is_empty()
            || owner.status().await?.get("engine_pid") != Some(&json!(owner.engine))
        {
            return Err(OWNER);
        }
        live::observe_engine(owner.engine).await?;
        put(row, "owner_recovered", json!(true))?;
    }
    put(row, "authority", Host::authority(&observer, home.salt)?)?;
    outcome.map_err(|_| WRONG)??;
    observer.ensure_released()?;
    put(row, "shutdown", json!(true))
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let mut managed = json!({});
    let mut attached = json!({});
    let mut attempted = 1;
    let mut observed = 0;
    let outcome: Result<()> = async {
        let limits = ctx.fixtures.json("limits-host.json")?;
        if limits.pointer("/host/deadlineMs") != Some(&json!(5000))
            || limits.pointer("/host/setupRangeMs") != Some(&json!([1000,2000]))
            || limits.pointer("/host/expiryRangeMs") != Some(&json!([4750,5250]))
            || limits.pointer("/host/releaseMs") != Some(&json!(2000))
        {
            return Err(INPUT);
        }
        let first = live::with_home(ctx, async |home| {
            exercise(ctx, home, None, &mut managed).await?;
            Ok(home.salt)
        }).await?;
        observed += 1;
        compare_mode(&managed, false, &mut Checks::default())?;
        attempted += 1;
        let profile = Profile {
            pending_limit: Some(NonZeroUsize::MIN),
            request_timeout_seconds: NonZeroU32::new(SERVICE_SECONDS),
            ..Profile::default()
        };
        live::with_profile(ctx, Observer::new(), profile, async |service| {
            if first == service.home.salt {
                return Err(OWNER);
            }
            exercise(ctx, service.home, Some(service), &mut attached).await
        }).await?;
        observed += 1;
        Ok(())
    }.await;
    Ok(Observation {
        attempted, observed,
        data: json!({
            "denominator":2, "attempted":attempted, "observed":observed,
            "managed":managed, "attached":attached,
            "failed":matches!(outcome, Err(Fault::Fail(_))),
            "blocked":matches!(outcome, Err(Fault::Blocked(_)))
        }),
    })
}

fn compare_mode(row: &Value, attached: bool, checks: &mut Checks) -> Result<()> {
    checks.require(row.get("attached") == Some(&json!(attached)) && flag(row, "shutdown")
        && (!attached || flag(row, "owner_recovered")), "host ownership or recovery")?;
    let frame = row.get("authority").ok_or(RECORD)?;
    checks.require(flag(frame, "installation"), SALT)?;
    checks.require(flag(frame, "normal"), PRIORITY)?;
    checks.witness(num(frame, "frames")? > 0 && (!attached
        || (num(frame, "peak_slots")? > 0 && num(frame, "peak_bytes")? > 0)),
        "missing host frame or admission observations")?;
    turns::compare(row, attached, checks)?;
    pressure::compare(row, attached, checks)?;
    failures::compare(row, attached, checks)
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    checks.require(!flag(data, "failed"), "host invocation or cleanup failed")?;
    checks.witness(!flag(data, "blocked") && num(data, "observed")? == 2
        && num(data, "attempted")? == 2 && num(data, "denominator")? == 2,
        "missing host activation or independent observation")?;
    let managed = data.get("managed").ok_or(RECORD)?;
    let attached = data.get("attached").ok_or(RECORD)?;
    compare_mode(managed, false, checks)?;
    compare_mode(attached, true, checks)?;
    checks.require(managed.pointer("/pressure/delay") == attached.pointer("/pressure/delay")
        && managed.pointer("/native/retryable") == attached.pointer("/native/retryable")
        && managed.pointer("/native/delay") == attached.pointer("/native/delay"),
        "host retry classification changed")
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let row = data.get_mut("attached").ok_or(RECORD)?;
    let (path, value) = match reason {
        BUSY => ("/pressure/typed", json!(false)),
        SALT => ("/authority/installation", json!(false)),
        PRIORITY => ("/authority/normal", json!(false)),
        MEDIA => {
            row.pointer_mut("/images/spans").and_then(Value::as_array_mut)
                .and_then(Vec::pop).ok_or(RECORD)?;
            return Ok(());
        }
        USAGE => {
            let counts = row.pointer_mut("/turns/0/public").and_then(Value::as_array_mut).ok_or(RECORD)?;
            for count in counts {
                *count = json!(count.as_u64().and_then(|n| n.checked_mul(2)).ok_or(RECORD)?);
            }
            return Ok(());
        }
        DEADLINE => {
            let setup = row.pointer("/clock/setup_us").and_then(Value::as_u64).ok_or(RECORD)?;
            ("/clock/expiry_us", json!(setup + 5_000_000))
        }
        _ => return Err(RECORD),
    };
    *row.pointer_mut(path).ok_or(RECORD)? = value;
    Ok(())
}
