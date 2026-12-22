//! THINK-1, chat-turns, binding 2 (474b8271). A correct visible answer
//! alone cannot establish preservation, sampling or private channel safety.
mod channels;
mod client;
mod input;

use serde_json::{Value, json};
use splash_api::AdmissionState;
use splash_core::FrameType;

use super::live::{self, Live};
use super::observe::Observer;
use super::schema::cohort_tokens::TokenTable;
use super::{Checks, Context, Fault, Observation, Result};
use client::Answer;
use input::Inputs;

const HISTORY: &str = "history follows wrong flag";
const INVALID: Fault = Fault::Blocked("missing reasoning observation");
const TARGET: Fault = Fault::Blocked("missing reasoning control target");
const PER_MODE: usize = 14;

#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    streamed: bool,
    short: bool,
}

impl Trial {
    fn enabled(self) -> bool {
        matches!(self.name, "enabledKeep" | "enabledOmit" | "fallbackOnly" | "reasoningTool")
    }

    fn tool(self) -> bool {
        self.name == "reasoningTool"
    }
}

fn schedule(streamed: bool) -> impl Iterator<Item = Trial> {
    [
        "enabledKeep", "enabledOmit", "disabledKeep", "disabledOmit",
        "conflict", "fallbackOnly", "tinyTemperature", "reasoningTool",
    ].into_iter().flat_map(move |name| {
        let overlay = !matches!(name, "conflict" | "reasoningTool");
        std::iter::once(Trial { name, streamed, short: false })
            .chain(overlay.then_some(Trial { name, streamed, short: true }))
    })
}

fn flag(value: &Value, field: &str) -> bool {
    value.get(field).and_then(Value::as_bool) == Some(true)
}

fn number(value: &Value, field: &str) -> Result<u64> {
    value.get(field).and_then(Value::as_u64).ok_or(INVALID)
}

async fn exchange(
    live: &Live<'_>, inputs: &Inputs<'_>, table: &TokenTable, trial: Trial,
) -> Result<Value> {
    let wire = live.open_bytes(inputs.body(trial)?).await?.finish().await?;
    let snapshot = live.observer.snapshot()?;
    let id = wire.request_id(&snapshot)?;
    let request = snapshot.request(&id)?;
    let mut row = json!({
        "streamed": trial.streamed, "short": trial.short,
        "status": wire.status, "dispatches": request.count(FrameType::Request)
    });
    if wire.status == 200 && trial.name != "conflict" {
        let fields = row.as_object_mut().ok_or(INVALID)?;
        fields.insert("render".into(), inputs.render(trial, request)?);
        let answer = Answer::read(&wire, trial.streamed)?;
        fields.insert("channels".into(), channels::observe(trial, request, table, answer)?);
    }
    Ok(row)
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let inputs = Inputs::load(ctx)?;
    let table = TokenTable::load().await?;
    let observer = Observer::new();
    let (effective, sets, failure) = live::with_daemon(ctx, observer.clone(), async |live| {
        let mut sets = Vec::new();
        for streamed in [false, true] {
            let mut rows = Vec::new();
            let result: Result<()> = async {
                for trial in schedule(streamed) {
                    let row = exchange(live, &inputs, &table, trial).await?;
                    let grade = compare_row(&row, trial, &mut Checks::default());
                    rows.push(row);
                    grade?;
                }
                Ok(())
            }.await;
            sets.push(rows);
            if let Err(fault) = result {
                return Ok((live.effective_sha256, sets, Some(fault)));
            }
        }
        Ok((live.effective_sha256, sets, None))
    }).await?;
    let snapshot = observer.snapshot()?;
    let mut peak_slots = 0;
    let mut peak_input = 0;
    for event in snapshot.requests.values().flat_map(|request| &request.admission) {
        match event.state {
            AdmissionState::Acquired { slots } => peak_slots = peak_slots.max(slots),
            AdmissionState::Reserved { total, .. } | AdmissionState::Retained { total, .. } => {
                peak_input = peak_input.max(total);
            }
            _ => {}
        }
    }
    let observed = sets.iter().filter(|rows| rows.len() == PER_MODE).count();
    Ok(Observation {
        attempted: sets.len() as u64,
        observed: observed as u64,
        data: json!({
            "denominator": 2, "per_mode": PER_MODE, "sets": sets,
            "effective_sha256": effective, "peak_slots": peak_slots,
            "peak_input_bytes": peak_input, "dispatches": snapshot.dispatches(),
            "failed": matches!(failure, Some(Fault::Fail(_))),
            "blocked": matches!(failure, Some(Fault::Blocked(_))),
            "released": true
        }),
    })
}

const HOST: Trial = Trial { name: "enabledKeep", streamed: true, short: false };

pub(super) fn host_reasoning(
    ctx: &Context, request: &super::observe::Request, table: &TokenTable,
    visible: String, reasoning: String, completion: splash_core::Completion,
) -> Result<Value> {
    let answer = Answer {
        visible, reasoning,
        count: Some(u64::from(completion.usage.completion_tokens_details.reasoning_tokens)),
        finish: Some(completion.finish_reason.as_str().to_owned()),
        ..Answer::default()
    };
    Ok(json!({
        "render": Inputs::load(ctx)?.render(HOST, request)?,
        "channels": channels::observe(HOST, request, table, answer)?
    }))
}

pub(super) fn compare_host(row: &Value, checks: &mut Checks) -> Result<()> {
    compare_output(row, HOST, checks)
}

fn compare_row(row: &Value, trial: Trial, checks: &mut Checks) -> Result<()> {
    checks.require(row.get("streamed").and_then(Value::as_bool) == Some(trial.streamed)
        && row.get("short").and_then(Value::as_bool) == Some(trial.short),
        "wrong reasoning request variant")?;
    let status = number(row, "status")?;
    let dispatches = number(row, "dispatches")?;
    if trial.name == "conflict" {
        return checks.require(status == 400 && dispatches == 0, "conflicting enablement accepted");
    }
    checks.require(status == 200 && dispatches == 1, "wrong reasoning status or dispatch")?;
    compare_output(row, trial, checks)
}

fn compare_output(row: &Value, trial: Trial, checks: &mut Checks) -> Result<()> {
    let render = row.get("render").ok_or(INVALID)?;
    let preserve = matches!(trial.name, "enabledKeep" | "disabledKeep" | "fallbackOnly");
    checks.require(render.get("marker").and_then(Value::as_bool) == Some(preserve), HISTORY)?;
    checks.require(flag(render, "before") && flag(render, "bytes") && flag(render, "tokens"),
        "wrong reasoning history bytes or token ids")?;
    checks.require(flag(render, "effort") && flag(render, "budget"), "wrong effort or budget")?;
    let bits = if trial.name == "tinyTemperature" { 0x3c23d70a } else { 0 };
    checks.require(number(render, "temperature")? == bits && flag(render, "defaults"),
        "wrong effective reasoning sampler")?;
    let (maximum, top_k) = if trial.short { (8, 0) } else { (256, 20) };
    checks.require(number(render, "maximum")? == maximum && number(render, "top_k")? == top_k
        && (!trial.short || number(render, "seed")? == u64::MAX - 1),
        "wrong completion cap top k or seed")?;
    channels::compare(row.get("channels").ok_or(INVALID)?, trial, checks)
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let sets = data.get("sets").and_then(Value::as_array).ok_or(INVALID)?;
    for (mode, rows) in sets.iter().enumerate() {
        let rows = rows.as_array().ok_or(INVALID)?;
        for (row, trial) in rows.iter().zip(schedule(mode == 1)) {
            compare_row(row, trial, checks)?;
        }
        if rows.len() != PER_MODE {
            checks.require(!flag(data, "failed"), "reasoning collection failed")?;
            checks.witness(false, "missing reasoning variant")?;
        }
    }
    checks.require(!flag(data, "failed"), "reasoning collection failed")?;
    checks.witness(!flag(data, "blocked") && sets.len() == 2
        && number(data, "denominator")? == 2 && number(data, "per_mode")? == PER_MODE as u64,
        "missing reasoning mode")?;
    checks.require(number(data, "dispatches")? == 26 && flag(data, "released"),
        "unexpected reasoning dispatch or release")
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let (path, from, to) = match reason {
        channels::CONTENT => ("/sets/0/0/channels/label", json!(1), json!(2)),
        channels::STREAM => ("/sets/1/0/channels/reasoning", json!(true), json!(false)),
        HISTORY => ("/sets/0/2/render/marker", json!(false), json!(true)),
        channels::ARGUMENTS => ("/sets/0/13/channels/in_arguments", json!(false), json!(true)),
        _ => return Err(TARGET),
    };
    let field = data.pointer_mut(path).ok_or(TARGET)?;
    if *field != from {
        return Err(TARGET);
    }
    *field = to;
    Ok(())
}
