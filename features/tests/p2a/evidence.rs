//! Only numeric observations, classification codes and comparison flags
//! cross this boundary. Never serialize the World or running services.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use serde_json::{Value, json};

use super::fixtures::{hex, read};
use super::{Case, Fault, Result};
use Fault::{Blocked, Fail};

const INVALID: Fault = Blocked("invalid sanitized evidence");
const RECEIPT_LIMIT: u64 = 16 << 20;

#[derive(Clone)]
pub struct Observation {
    pub attempted: u64,
    pub observed: u64,
    pub data: Value,
}

fn safe(value: &Value) -> bool {
    match value {
        Value::String(_) => false,
        Value::Array(items) => items.iter().all(safe),
        Value::Object(fields) => fields.iter().all(|(key, child)| {
            !key.is_empty() && key.len() <= 80
                && key.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
                && safe(child)
        }),
        Value::Bool(_) | Value::Number(_) | Value::Null => true,
    }
}

impl Observation {
    pub(super) fn validate(&self) -> Result<()> {
        if self.attempted == 0 || self.observed > self.attempted
            || !self.data.as_object().is_some_and(|fields| !fields.is_empty())
            || !safe(&self.data)
        {
            return Err(INVALID);
        }
        Ok(())
    }

    pub(super) fn document(&self) -> Value {
        json!({"attempted": self.attempted, "observed": self.observed, "data": self.data})
    }

    pub(super) fn parent(
        dir: &Path, digest: &str, command: &str, identity: &Value,
    ) -> Result<Self> {
        let path = dir.join(command).join("receipt.json");
        let bytes = read(&path, RECEIPT_LIMIT)?;
        if hex(&bytes) != digest || !fs::metadata(&path).map_err(|_| INVALID)?.permissions().readonly() {
            return Err(Blocked("unverified parent digest or protection"));
        }
        let doc: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
        let original = doc.get("observation").ok_or(INVALID)?;
        if doc.get("identity") != Some(identity)
            || doc.get("command").and_then(Value::as_str) != Some(command)
            || doc.get("exit").and_then(Value::as_u64) != Some(0)
            || doc.get("cleanup").and_then(Value::as_bool) != Some(true)
            || doc.get("accepted").and_then(Value::as_bool) != Some(true)
            || doc.get("observation_sha256").and_then(Value::as_str) != Some(digest_of(original)?.as_str())
        {
            return Err(Blocked("stale or unsuccessful positive observation"));
        }
        let evidence = Self {
            attempted: original.get("attempted").and_then(Value::as_u64).ok_or(INVALID)?,
            observed: original.get("observed").and_then(Value::as_u64).ok_or(INVALID)?,
            data: original.get("data").ok_or(INVALID)?.clone(),
        };
        evidence.validate()?;
        Ok(evidence)
    }
}

#[derive(Default)]
pub struct Checks {
    results: Vec<(&'static str, bool)>,
    fault: Option<Fault>,
}

impl Checks {
    pub fn require(&mut self, ok: bool, name: &'static str) -> Result<()> {
        self.record(ok, name, Fail(name))
    }

    pub fn witness(&mut self, ok: bool, name: &'static str) -> Result<()> {
        self.record(ok, name, Blocked(name))
    }

    fn record(&mut self, ok: bool, name: &'static str, fault: Fault) -> Result<()> {
        self.results.push((name, ok));
        if !ok {
            self.fault.get_or_insert(fault);
            return Err(fault);
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Report {
    baseline: Checks,
    rejections: Vec<Value>,
}

impl Report {
    pub(super) fn grade(
        &mut self, case: &Case, observation: &Observation, reasons: &[String],
        parent: Option<&str>,
    ) -> Result<()> {
        observation.validate()?;
        (case.compare)(&observation.data, &mut self.baseline)?;
        if let Some(fault) = self.baseline.fault {
            return Err(fault);
        }
        if observation.observed == 0 || reasons.is_empty()
            || !reasons.iter().all(|reason| {
                self.baseline.results.iter().any(|(name, ok)| *ok && *name == reason.as_str())
            })
        {
            return Err(Blocked("missing baseline observation or named assertion"));
        }
        let Some(parent) = parent else { return Ok(()) };
        let original = digest_of(&observation.document())?;
        for reason in reasons {
            let mut copy = observation.data.clone();
            (case.mutate)(&mut copy, reason)?;
            if copy == observation.data {
                return Err(Fail("mutation left its input unchanged"));
            }
            let mut checks = Checks::default();
            let outcome = (case.compare)(&copy, &mut checks);
            let Some(fault) = checks.fault else {
                return Err(Fail("mutation did not trigger a predicate"));
            };
            let (rejection, class) = match fault {
                Fail(label) => (label, "FAIL"),
                Blocked(label) => (label, "BLOCKED"),
            };
            let missing = matches!(reason.as_str(),
                "missing active matcher evidence" | "no observed denial attempt");
            if rejection != reason || outcome != Err(fault)
                || matches!(fault, Blocked(_)) != missing
                || checks.results.iter().filter(|(_, ok)| !ok).count() != 1
            {
                return Err(Fail("unrelated control rejection"));
            }
            self.rejections.push(json!({
                "parent_sha256": parent, "observation_sha256": original,
                "assertion": rejection, "classification": class, "checks": checks.results,
            }));
        }
        Ok(())
    }

    pub(super) fn document(&self) -> Value {
        json!({"assertions": self.baseline.results, "rejections": self.rejections})
    }
}

pub(super) fn digest_of(value: &Value) -> Result<String> {
    Ok(hex(&serde_json::to_vec(value).map_err(|_| INVALID)?))
}

pub(super) fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    let error = Blocked("incomplete or duplicate evidence");
    if bytes.len() as u64 > RECEIPT_LIMIT {
        return Err(INVALID);
    }
    let mut output = OpenOptions::new().write(true).create_new(true).mode(0o400)
        .open(path).map_err(|_| error)?;
    output.write_all(bytes).and_then(|()| output.sync_all()).map_err(|_| error)
}
