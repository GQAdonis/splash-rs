//! One process, one selected scenario, one opportunity to collect evidence.
use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use cucumber::{StatsWriter, World as _, WriterExt as _, given, then, when, writer};
use serde_json::json;
use tokio::runtime::Builder;
use tokio::signal::unix::{SignalKind, signal};

use super::evidence::{self, Report};
use super::packet::Packet;
use super::{Context, Fault, Fixtures, Observation, Result, collect};
use Fault::Blocked;

enum Input {
    Live(Context),
    Control(Observation),
}

static PACKET: OnceLock<Packet> = OnceLock::new();
static INPUT: OnceLock<Input> = OnceLock::new();
static START: OnceLock<()> = OnceLock::new();
static SAMPLE: OnceLock<Result<Observation>> = OnceLock::new();
static GRADE: OnceLock<(Report, Result<()>)> = OnceLock::new();
const MISSING: Fault = Blocked("incomplete or duplicate scenario");
const IO: Fault = Blocked("scratch isolation unavailable");

#[derive(Default, Debug, cucumber::World)]
struct Journey;

#[given(regex = r"^the reviewed inputs for ([A-Z]+-1) in an isolated case$")]
fn reviewed(_: &mut Journey, id: String) -> std::result::Result<(), &'static str> {
    if START.set(()).is_err() || PACKET.get().is_none_or(|p| p.case.id != id)
        || INPUT.get().is_none()
    {
        return Err("unbound or duplicate case");
    }
    Ok(())
}

#[when("the isolated UAR provider runs both jobs after refusing invalid and foreign IDs")]
#[when("a client requests complete and streamed calls and replays their results")]
#[when("four concurrent clients request fifty constrained answers and exercise pattern limits")]
#[when("a client crosses reasoning and preservation flags in both response modes")]
#[when("a client discovers the model, receives both response modes and loses an engine")]
#[when("a reader submits inline pictures, pages and prohibited or excessive inputs")]
#[when("local clients hold uploads, exhaust both budgets and disconnect during work")]
#[when("an application makes the same rich requests through Managed and Attach")]
async fn observe(_: &mut Journey) -> std::result::Result<(), &'static str> {
    let packet = PACKET.get().ok_or("unbound case")?;
    if START.get().is_none() || SAMPLE.get().is_some() {
        return Err("out of sequence");
    }
    let result = match INPUT.get().ok_or("missing input")? {
        Input::Live(ctx) => collect(packet.case.id, ctx).await,
        Input::Control(parent) => Ok(parent.clone()),
    };
    let ok = result.is_ok();
    SAMPLE.set(result).map_err(|_| "duplicate observation")?;
    if !ok {
        return Err("collection unsuccessful");
    }
    Ok(())
}

#[then("both answers depend on the right weather executions and account for every turn")]
#[then("rendering, typed arguments, indexed fragments, finish reasons and replay agree")]
#[then("every answer finishes naturally with its own masks and each timeout is witnessed")]
#[then("private reasoning follows the chosen history rule and stays out of content and tools")]
#[then("finish timing and usage match the frames and a broken stream reports the failure")]
#[then("page facts and pixels stay ordered, the worker is confined and failures release resources")]
#[then("the service enforces each deadline and capacity limit and releases charges at last use")]
#[then("typed failures, usage, media, deadlines and engine ownership survive the mode change")]
fn compare(_: &mut Journey) -> std::result::Result<(), &'static str> {
    let packet = PACKET.get().ok_or("unbound case")?;
    let Some(Ok(sample)) = SAMPLE.get() else { return Err("missing observation") };
    let mut report = Report::default();
    let result = report.grade(packet.case, sample, &packet.reasons, packet.parent.as_deref());
    GRADE.set((report, result)).map_err(|_| "duplicate comparison")?;
    result.map_err(|_| "comparison failed")?;
    if packet.parent.is_some() {
        return Err("all named control mutations rejected");
    }
    Ok(())
}

async fn cucumber(packet: &Packet) -> Result<()> {
    let writer = Journey::cucumber()
        .with_writer(writer::Basic::new(std::io::sink(), writer::Coloring::Never, 0).summarized())
        .max_concurrent_scenarios(1)
        .fail_on_skipped()
        .fail_fast()
        .run(concat!(env!("CARGO_MANIFEST_DIR"), "/p2a"))
        .await;
    if let Some(Err(fault)) = SAMPLE.get() {
        return Err(*fault);
    }
    GRADE.get().ok_or(MISSING)?.1?;
    let negative = packet.parent.is_some();
    if writer.execution_has_failed() != negative
        || writer.failed_steps() != usize::from(negative)
        || writer.passed_steps() != 3 - usize::from(negative)
        || writer.skipped_steps() != 0
        || writer.retried_steps() != 0
        || writer.parsing_errors() != 0
        || writer.hook_errors() != 0
        || writer.pending_steps() != 0
        || writer.pending_hooks() != 0
        || writer.pending_failures() != 0
    {
        return Err(MISSING);
    }
    Ok(())
}

async fn supervised(packet: &Packet) -> Result<()> {
    let mut interrupt = signal(SignalKind::interrupt()).map_err(|_| IO)?;
    let mut terminate = signal(SignalKind::terminate()).map_err(|_| IO)?;
    let work = cucumber(packet);
    tokio::pin!(work);
    // Never drop an in-flight collector owning children. Drain its bounded
    // shutdown and retain any witnessed failure even on interruption.
    tokio::select! {
        biased;
        _ = interrupt.recv() => (),
        _ = terminate.recv() => (),
        result = &mut work => return result,
    }
    work.await?;
    Err(Blocked("interrupted"))
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Self> {
        let temp = std::env::temp_dir().canonicalize().map_err(|_| IO)?;
        let path = temp.join(format!("p2a-{}-{}", std::process::id(), timestamp()?));
        fs::DirBuilder::new().mode(0o700).create(&path).map_err(|_| IO)?;
        let guard = Self(path);
        if guard.0.metadata().map_err(|_| IO)?.permissions().mode() & 0o777 != 0o700 {
            return Err(IO);
        }
        Ok(guard)
    }

    fn remove(mut self) -> Result<()> {
        let path = std::mem::take(&mut self.0);
        fs::remove_dir_all(&path).map_err(|_| IO)?;
        if path.try_exists().map_err(|_| IO)? {
            return Err(IO);
        }
        Ok(())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

fn prepare(packet: &Packet) -> Result<Input> {
    if let Some(digest) = &packet.parent {
        let dir = packet.dir.parent().ok_or(IO)?;
        let positive = format!("scn-{}", packet.case.id.to_ascii_lowercase());
        Ok(Input::Control(Observation::parent(dir, digest, &positive, &packet.identity)?))
    } else {
        Ok(Input::Live(Context {
            fixtures: Fixtures::load()?,
            scratch: PathBuf::new(),
            pattern_base_rss_bytes: packet.identity.get("pattern_base_rss_bytes")
                .and_then(serde_json::Value::as_u64).ok_or(IO)?,
            host_monitor: packet.identity.get("host_monitor")
                .and_then(serde_json::Value::as_str).map(str::to_owned),
        }))
    }
}

fn execute(packet: &Packet, mut input: Input, scratch: &Scratch) -> Result<()> {
    if let Input::Live(ctx) = &mut input {
        ctx.scratch.clone_from(&scratch.0);
    }
    INPUT.set(input).map_err(|_| MISSING)?;
    let runtime = Builder::new_multi_thread().enable_all().build().map_err(|_| IO)?;
    runtime.block_on(supervised(packet))
}

fn timestamp() -> Result<u128> {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|t| t.as_nanos()).map_err(|_| IO)
}

pub fn run() -> Result<u8> {
    let started = timestamp()?;
    PACKET.set(Packet::open()?).map_err(|_| MISSING)?;
    let packet = PACKET.get().ok_or(MISSING)?;
    let (result, cleanup) = match prepare(packet) {
        Ok(input) => {
            let scratch = Scratch::new()?;
            (execute(packet, input, &scratch), scratch.remove())
        }
        Err(fault) => (Err(fault), Ok(())),
    };
    let outcome = result.and(cleanup);
    let exit: u8 = match outcome {
        Ok(()) if packet.parent.is_some() => 101,
        Ok(()) => 0,
        Err(_) => 2,
    };
    let observation = SAMPLE.get().and_then(|r| r.as_ref().ok())
        .filter(|s| s.validate().is_ok()).map(Observation::document);
    let digest = observation.as_ref().map(evidence::digest_of).transpose()?;
    let receipt = json!({
        "identity": packet.identity, "command": packet.command, "argv": packet.argv,
        "parent_sha256": packet.parent, "observation_sha256": digest,
        "observation": observation, "selected": usize::from(START.get().is_some()),
        "comparison": GRADE.get().map(|(report, _)| report.document()),
        "started_ns": started, "finished_ns": timestamp()?,
        "scratch_removed": cleanup.is_ok(), "cleanup": outcome.is_ok(),
        "accepted": outcome.is_ok(), "exit": exit,
        "fault": outcome.err().map(|e| format!("{e:?}")),
    });
    let bytes = serde_json::to_vec(&receipt).map_err(|_| IO)?;
    evidence::create(&packet.dir.join("receipt.json"), &bytes)?;
    outcome?;
    if packet.parent.is_some() {
        for predicate in &packet.reasons {
            println!("{} rejected {predicate}", packet.case.id);
        }
    }
    println!("{} receipt sha256 {}", packet.command, super::fixtures::hex(&bytes));
    Ok(exit)
}
