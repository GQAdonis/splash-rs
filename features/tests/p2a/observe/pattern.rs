//! The worker samples its matching thread. The host receives the original
//! bounded report once, after both processes have been reaped. Replaying
//! callbacks here would measure the host thread and charge IPC to the search.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use splash_api::AdmissionState;
use splash_core::{Observation, PatternObserver, PatternReport};

use super::{Fault, Result};

pub trait PatternWitness: Send + Sync {
    fn opened(&self, request_id: &str, validation_id: usize);
    fn core(&self, request_id: &str, event: Observation);
    fn admission(&self, request_id: &str, state: AdmissionState);
}

pub struct Receipt {
    pub before: Instant,
    pub wall_ns: u64,
    pub after: Instant,
    pub report: PatternReport,
}

pub struct PatternTrace {
    pub request_id: Arc<str>,
    pub validation_id: usize,
    pub opened_at: Instant,
    report: OnceLock<Receipt>,
    lost: AtomicBool,
}

impl PatternTrace {
    pub(super) fn new(
        request_id: Arc<str>,
        validation_id: usize,
        witness: &dyn PatternWitness,
    ) -> Arc<Self> {
        let opened_at = Instant::now();
        witness.opened(&request_id, validation_id);
        Arc::new(Self {
            request_id,
            validation_id,
            opened_at,
            report: OnceLock::new(),
            lost: AtomicBool::new(false),
        })
    }

    pub fn receipt(&self) -> Result<&Receipt> {
        let receipt = self.report.get().ok_or(Fault::Blocked("missing validation worker report"))?;
        if self.lost.load(Ordering::Acquire) || receipt.report.lost != 0 {
            return Err(Fault::Blocked("incomplete validation worker report"));
        }
        Ok(receipt)
    }
}

impl PatternObserver for PatternTrace {
    fn measured(&self, report: &PatternReport) {
        let before = Instant::now();
        let wall = ClockId::CLOCK_MONOTONIC.now().ok()
            .and_then(|t| u64::try_from(t.num_nanoseconds()).ok());
        let after = Instant::now();
        let Some(wall_ns) = wall else {
            self.lost.store(true, Ordering::Release);
            return;
        };
        if report.samples.len() > 1024
            || self.report.set(Receipt { before, wall_ns, after, report: report.clone() }).is_err()
        {
            self.lost.store(true, Ordering::Release);
        }
    }
}
