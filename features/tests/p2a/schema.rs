//! SCHEMA-1, structured-generation, binding 4 (87ecfa1a). Only the fifty
//! strict requests belong in the denominator. Neither a policy exercise nor
//! a timing sample can replace an interrupted or missing answer.
mod cohort;
pub(super) mod cohort_tokens;
mod policy;
mod timing;
mod watch;
mod workers;

use serde_json::{Value, json};

use super::{Checks, Context, Fault, Observation, Result};
use cohort_tokens::TokenTable;

const MISSING: Fault = Fault::Blocked("missing schema observation");

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let table = TokenTable::load().await?;
    let cohort = cohort::collect(ctx, &table).await?;
    // Preserve the denominator and all earlier observations even if a later
    // service fails to start or clean up. Never retry a failed scope.
    let mut policy = Value::Null;
    let mut timing = Value::Null;
    let rest: Result<()> = async {
        if cohort.data.get("effective_sha256").is_none_or(Value::is_null)
            || cohort.data.get("failed") != Some(&Value::Bool(false))
            || cohort.data.get("blocked") != Some(&Value::Bool(false))
        {
            return Err(MISSING);
        }
        policy = policy::collect(ctx, &table).await?;
        // Preserve the actual rows on incomplete egress coverage and stop
        // before another live scope. The full comparator runs on the receipt.
        if policy.get("network").is_none_or(Value::is_null) {
            return Err(MISSING);
        }
        timing = timing::collect(ctx, &table).await?;
        Ok(())
    }.await;
    Ok(Observation {
        attempted: cohort.attempted,
        observed: cohort.observed,
        data: json!({
            "cohort": cohort.data, "policy": policy, "timing": timing,
            "failed": matches!(rest, Err(Fault::Fail(_))),
            "blocked": matches!(rest, Err(Fault::Blocked(_))),
        }),
    })
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    cohort::compare(data.get("cohort").ok_or(MISSING)?, checks)?;
    checks.require(data.get("failed").and_then(Value::as_bool) == Some(false),
        "schema service exercise failed")?;
    let policy = data.get("policy").ok_or(MISSING)?;
    checks.witness(policy.is_object(), "missing schema policy exercise")?;
    policy::compare(policy, checks)?;
    checks.witness(data.get("blocked").and_then(Value::as_bool) == Some(false),
        "missing schema timing exercise")?;
    timing::compare(data.get("timing").ok_or(MISSING)?, checks)
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    match reason {
        cohort::NATURAL | cohort::ASSOCIATION | cohort::KEY | cohort::ACTIVE =>
            cohort::mutate(data.get_mut("cohort").ok_or(MISSING)?, reason),
        "wrong sibling mask" | "wrong child mask" =>
            policy::mutate(data.get_mut("policy").ok_or(MISSING)?, reason),
        "single match overrun" | "cumulative matching overrun" | "wrong cumulative clock"
        | "late cancellation request" | "late matcher interruption" | "missing active matcher evidence" =>
            timing::mutate(data.get_mut("timing").ok_or(MISSING)?, reason),
        _ => Err(Fault::Blocked("unknown schema control")),
    }
}
