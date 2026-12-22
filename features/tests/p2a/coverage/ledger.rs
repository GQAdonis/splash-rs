//! Only IDs and numeric lifecycle metadata enter this bounded queue. No
//! descriptor operations, waits or host round trips on the callback path.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::Receiver;

use serde::{Deserialize, Serialize};
use splash_core::ValidationEvent;

use super::{Fault, MEMORY, Result, Status};

pub(super) enum Event {
    Validation(String, ValidationEvent),
    Delivery(Window),
    Policy(String),
}

#[derive(Serialize)]
pub(super) struct Window {
    pub pid: u32,
    pub id: u64,
    pub begin_ns: u64,
    pub end_ns: u64,
}

#[derive(Serialize)]
struct Launch {
    pid: u32,
    before_ns: u64,
    after_ns: u64,
    reaped_ns: u64,
}

#[derive(Serialize)]
struct Worker {
    supervisor: Launch,
    worker: Launch,
    peak_bytes: u64,
}

#[derive(Default, Serialize)]
pub(super) struct Ledger {
    workers: BTreeMap<String, Worker>,
    deliveries: Vec<Window>,
    pub policy: Option<String>,
}

impl Ledger {
    pub fn drain(events: &Receiver<Event>, status: &mut Status) -> Self {
        use ValidationEvent::{Launched, Reaped, Released, Supervisor};
        let mut ledger = Self::default();
        let mut sessions = BTreeMap::<String, Vec<ValidationEvent>>::new();
        for event in events.try_iter() {
            match event {
                Event::Validation(id, v) => {
                    if matches!(v, Reaped { peak_bytes, .. } if peak_bytes > MEMORY) {
                        status.fail("validation process exceeded 512 MiB");
                    }
                    sessions.entry(id).or_default().push(v);
                }
                Event::Delivery(window) => ledger.deliveries.push(window),
                Event::Policy(digest) => status.need(ledger.policy.replace(digest).is_none()),
            }
        }
        for (id, session) in sessions {
            let [
                Supervisor { pid: parent, before_ns: first, after_ns: second },
                Launched { pid, before_ns, after_ns },
                Reaped { pid: exited, reaped_ns, peak_bytes, success: true, intervened: false },
                Released { pid: owner, reaped_ns: last, success: true },
            ] = session.as_slice() else {
                status.need(false);
                continue;
            };
            status.need(parent == owner && pid == exited && pid != parent && *pid > 1
                && *parent > 1 && first <= second && second <= last && first <= before_ns
                && before_ns <= after_ns && after_ns <= reaped_ns && reaped_ns <= last
                && (1..MEMORY).contains(peak_bytes));
            ledger.workers.insert(id, Worker {
                supervisor: Launch {
                    pid: *parent, before_ns: *first, after_ns: *second, reaped_ns: *last,
                },
                worker: Launch {
                    pid: *pid, before_ns: *before_ns, after_ns: *after_ns, reaped_ns: *reaped_ns,
                },
                peak_bytes: *peak_bytes,
            });
        }
        ledger
    }

    pub fn compare_workers(&self, rows: &[Lifetime], bounds: &Bounds, status: &mut Status) {
        // Never zip by launch order. Four concurrent requests may finish in
        // any order. A PID alone also cannot identify an incarnation.
        status.need(self.workers.len() == rows.len());
        let mut incarnations = BTreeSet::new();
        for row in rows {
            for process in [&row.supervisor, &row.worker] {
                status.need(incarnations.insert((process.pid, process.born_ns)));
            }
            if row.peak_bytes > MEMORY || row.limit_breaches != 0 {
                status.fail("validation process exceeded 512 MiB");
            }
        }
        for (id, session) in &self.workers {
            let mut matching = rows.iter().filter(|row| row.request == *id);
            let Some(row) = matching.next() else {
                status.need(false);
                continue;
            };
            let supervisor = &row.supervisor;
            let worker = &row.worker;
            status.need(matching.next().is_none()
                && supervisor.matches(&session.supervisor, bounds, std::process::id())
                && worker.matches(&session.worker, bounds, supervisor.pid)
                && supervisor.born_ns <= worker.born_ns
                && session.worker.reaped_ns <= supervisor.reaped_ns
                && row.hard_bytes == MEMORY && row.enforced_ns > 0
                && row.enforced_ns <= worker.born_ns && row.through_ns >= worker.reaped_ns
                && row.independent_peak && row.peak_bytes == session.peak_bytes && row.lost == 0);
        }
    }

    pub fn compare_deliveries(&self, case: &str, rows: &[Delivery], bounds: &Bounds, status: &mut Status) {
        let modes: &[&str] = match case {
            "HOST-1" => &["managed", "http", "attach"],
            "WIRE-1" => &["loss"],
            _ => &[],
        };
        status.need(rows.len() == modes.len() && self.deliveries.len() == modes.len());
        for row in rows {
            if row.logged != 0 || row.other_recipients != 0 || row.requester_deliveries > 1 {
                status.fail("private error disclosed or duplicated");
            }
        }
        let mut previous = bounds.start_ns;
        for ((mode, local), row) in modes.iter().zip(&self.deliveries).zip(rows) {
            status.need(row.mode == *mode && row.pid == local.pid && row.id == local.id
                && row.parent == std::process::id() && row.executable == bounds.engine
                && bounds.start_ns <= row.born_ns && row.born_ns <= local.begin_ns
                && previous <= local.begin_ns && local.begin_ns < local.end_ns
                && local.end_ns <= bounds.end_ns && local.begin_ns <= row.cause_ns
                && row.cause_ns <= row.delivered_ns && row.delivered_ns <= local.end_ns
                && row.covered_from_ns <= local.begin_ns && row.covered_from_ns >= bounds.start_ns
                && row.covered_through_ns >= bounds.end_ns && row.covered_through_ns <= bounds.host_end_ns
                && row.requester_deliveries == 1
                && row.recipient_bound && row.all_recipients && row.all_log_sinks && row.discarded
                && row.lost == 0);
            if (*mode == "loss" && row.native_frames != 0) || row.native_frames > 1 {
                status.fail("competing native error frame");
            }
            status.need(*mode == "loss" || row.native_frames == 1);
            previous = local.end_ns;
        }
        if let [managed, http, attach] = rows {
            status.need((managed.pid, managed.born_ns) != (http.pid, http.born_ns)
                && (http.pid, http.born_ns) == (attach.pid, attach.born_ns) && http.id != attach.id);
        }
    }

    pub fn minimum(&self, case: &str) -> Result<()> {
        let minimum = match case {
            "SCHEMA-1" => 50 + 1 + 5,
            "HOST-1" => 2,
            _ => 0,
        };
        if self.workers.len() < minimum || (case == "SCHEMA-1") != self.policy.is_some() {
            return Err(Fault::Blocked("missing monitored validation or policy window"));
        }
        Ok(())
    }
}

pub(super) struct Bounds<'a> {
    pub start_ns: u64,
    pub end_ns: u64,
    pub host_end_ns: u64,
    pub start_mono_ns: u64,
    pub end_mono_ns: u64,
    pub validation_worker: &'a str,
    pub engine: &'a str,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Process {
    pid: u32,
    parent: u32,
    executable: String,
    born_ns: u64,
    reaped_ns: u64,
}

impl Process {
    fn matches(&self, local: &Launch, bounds: &Bounds, parent: u32) -> bool {
        self.pid == local.pid && self.parent == parent && self.executable == bounds.validation_worker
            && bounds.start_mono_ns <= local.before_ns && local.before_ns <= self.born_ns
            && self.born_ns <= local.after_ns && self.born_ns < self.reaped_ns
            && self.reaped_ns <= local.reaped_ns && local.reaped_ns <= bounds.end_mono_ns
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Lifetime {
    request: String,
    supervisor: Process,
    worker: Process,
    hard_bytes: u64,
    enforced_ns: u64,
    through_ns: u64,
    independent_peak: bool,
    peak_bytes: u64,
    limit_breaches: u64,
    lost: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Delivery {
    mode: String,
    pid: u32,
    parent: u32,
    executable: String,
    born_ns: u64,
    id: u64,
    cause_ns: u64,
    delivered_ns: u64,
    covered_from_ns: u64,
    covered_through_ns: u64,
    native_frames: u64,
    requester_deliveries: u64,
    recipient_bound: bool,
    all_recipients: bool,
    all_log_sinks: bool,
    logged: u64,
    other_recipients: u64,
    discarded: bool,
    lost: u64,
}
