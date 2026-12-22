//! LIMIT-1, chat-transport, binding 2 (474b8271). HTTP status alone cannot
//! distinguish admission failures from native overload or JSON rejection.
//! Keep only numeric observations and flags from the port-correlated ledger.
mod cases;
mod clocks;
mod pressure;
mod raw;

use std::num::{NonZeroU32, NonZeroUsize};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::live::{self, Live, Profile};
use super::observe::{Observer, Request, Snapshot};
use super::{Checks, Context, Fault, Observation, Result};

const MIB: usize = 1 << 20;
const MISSING: Fault = Fault::Blocked("missing limit observation or synchronization");
const LEAK: &str = "retained capacity after release";
const BRANCH: &str = "wrong aggregate branch";
const MISSED: &str = "missed upload deadline";
const PREMATURE: &str = "premature retained-byte release";

#[derive(Default, Serialize, Deserialize)]
struct Sample {
    effective_sha256: Vec<[u8; 32]>,
    variants: Vec<cases::Row>,
    saturation: Option<pressure::Saturation>,
    retained: Option<pressure::Retention>,
    aggregate: Option<pressure::Aggregate>,
    edge: Option<cases::Edge>,
    small: Option<cases::Edge>,
    clocks: Vec<clocks::Clock>,
    recoveries: Vec<cases::Row>,
    released: bool,
}

#[derive(Serialize, Deserialize)]
struct Evidence {
    denominator: usize,
    samples: Vec<Sample>,
    failed: bool,
    blocked: bool,
}

fn settings(cap: usize, outer: u32) -> Profile {
    Profile {
        body_limit_bytes: if cap == 128 * MIB { None } else { NonZeroUsize::new(cap) },
        request_timeout_seconds: NonZeroU32::new(outer),
        ..Profile::default()
    }
}

impl Sample {
    async fn deadline(&mut self, live: &Live<'_>, seed: &str, outer: u32, target: u32) -> Result<()> {
        let clock = clocks::measure(live, outer, target).await?;
        let verdict = clock.compare(&mut Checks::default(), target);
        self.clocks.push(clock);
        verdict?;
        self.recoveries.push(cases::follow(live, seed).await?);
        Ok(())
    }

    async fn run(
        &mut self, ctx: &Context, inputs: &Value, seed: &str, high: bool,
    ) -> Result<()> {
        let cap = if high { 320 } else { 128 } * MIB;
        if !high {
            // Separate lifetimes keep the live cancellation traffic out of
            // the short retained-job window and the upload timing samples.
            let schema = ctx.fixtures.json("schema.json")?;
            live::with_daemon(ctx, Observer::new(), async |live| {
                self.effective_sha256.push(live.effective_sha256);
                self.retained = Some(pressure::retained(live, seed, inputs, &schema).await?);
                self.variants = cases::variants(live, inputs, seed).await?;
                Ok(())
            }).await?;
            live::with_daemon(ctx, Observer::new(), async |live| {
                self.effective_sha256.push(live.effective_sha256);
                self.saturation = Some(pressure::saturation(live, seed).await?);
                Ok(())
            }).await?;
        }

        live::with_profile(ctx, Observer::new(), settings(cap, 60), async |live| {
            self.effective_sha256.push(live.effective_sha256);
            self.aggregate = Some(pressure::aggregate(live, seed, high).await?);
            for target in [30, 32] {
                self.deadline(live, seed, 60, target).await?;
            }
            self.edge = Some(cases::edge(live, seed, cap).await?);
            Ok(())
        }).await?;
        live::with_profile(ctx, Observer::new(), settings(cap, 5), async |live| {
            self.effective_sha256.push(live.effective_sha256);
            self.deadline(live, seed, 5, 5).await?;
            Ok(())
        }).await?;
        if !high {
            live::with_profile(ctx, Observer::new(), settings(MIB, 60), async |live| {
                self.effective_sha256.push(live.effective_sha256);
                self.small = Some(cases::edge(live, seed, MIB).await?);
                Ok(())
            }).await?;
        }
        // with_profile has joined the daemon and reconciled all charges.
        self.released = true;
        Ok(())
    }

    fn compare(&self, checks: &mut Checks, high: bool) -> Result<()> {
        checks.witness(self.effective_sha256.len() == if high { 2 } else { 5 },
            "missing effective admission settings")?;
        if !high {
            self.retained.as_ref().ok_or(MISSING)?.compare(checks)?;
            cases::compare(&self.variants, checks)?;
            self.saturation.as_ref().ok_or(MISSING)?.compare(checks)?;
            self.small.as_ref().ok_or(MISSING)?.compare(checks, MIB)?;
        }
        self.aggregate.as_ref().ok_or(MISSING)?.compare(checks, high)?;
        self.edge.as_ref().ok_or(MISSING)?.compare(checks, if high { 320 } else { 128 } * MIB)?;
        checks.witness(self.clocks.len() == 3 && self.recoveries.len() == 3,
            "missing upload deadline or recovery")?;
        for ((clock, row), target) in self.clocks.iter().zip(&self.recoveries).zip([30, 32, 5]) {
            clock.compare(checks, target)?;
            row.compare(checks, 200, false)?;
        }
        checks.require(self.released, LEAK)
    }
}

pub(super) async fn collect(ctx: &Context) -> Result<Observation> {
    let inputs = ctx.fixtures.json("limits-host.json")?;
    let seed = inputs.get("body").and_then(Value::as_str).ok_or(MISSING)?;
    if seed.len() != 150 || !seed.is_ascii()
        || inputs.get("bodyBytes").and_then(Value::as_u64) != Some(seed.len() as u64)
    {
        return Err(MISSING);
    }
    let mut evidence = Evidence {
        denominator: 2, samples: Vec::new(), failed: false, blocked: false,
    };
    let mut observed = 0;
    for high in [false, true] {
        let mut sample = Sample::default();
        let outcome = sample.run(ctx, &inputs, seed, high).await;
        evidence.samples.push(sample);
        if let Err(fault) = outcome {
            evidence.failed = matches!(fault, Fault::Fail(_));
            evidence.blocked = matches!(fault, Fault::Blocked(_));
            break;
        }
        observed += 1;
    }
    Ok(Observation {
        attempted: evidence.samples.len() as u64, observed,
        data: serde_json::to_value(evidence).map_err(|_| MISSING)?,
    })
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    let evidence: Evidence = serde_json::from_value(data.clone()).map_err(|_| MISSING)?;
    checks.require(!evidence.failed, "live admission or recovery failure")?;
    checks.witness(!evidence.blocked && evidence.denominator == 2 && evidence.samples.len() == 2,
        "incomplete pressure profiles or synchronization")?;
    for (i, profile) in evidence.samples.iter().enumerate() {
        profile.compare(checks, i == 1)?;
    }
    Ok(())
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let mut evidence: Evidence = serde_json::from_value(data.clone()).map_err(|_| MISSING)?;
    let [default, high] = evidence.samples.as_mut_slice() else { return Err(MISSING) };
    match reason {
        LEAK => default.aggregate.as_mut().ok_or(MISSING)?.remaining = 128 * MIB,
        BRANCH => high.aggregate.as_mut().ok_or(MISSING)?.peak = 512 * MIB,
        MISSED => {
            let clock = default.clocks.get_mut(1).ok_or(MISSING)?;
            clock.server_us = clock.server_us.checked_add(3_000_000).ok_or(MISSING)?;
        }
        PREMATURE => {
            let row = default.retained.as_mut().ok_or(MISSING)?;
            row.release_us = row.last_consumer_us.checked_sub(1).ok_or(MISSING)?;
        }
        _ => return Err(Fault::Blocked("unknown admission control")),
    }
    *data = serde_json::to_value(evidence).map_err(|_| MISSING)?;
    Ok(())
}
