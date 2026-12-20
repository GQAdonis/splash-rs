//! What one scenario started and observed.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;
use splash_features::codec::{Field, RoundTrip};
use splash_features::golden::GoldenFrame;
use splash_features::host::Host;
use splash_features::http::{ApiClient, CompletionSummary, StreamSummary};
use splash_features::probe::ConnectOutcome;
use splash_features::procs;
use splash_features::scratch::ScratchHome;
use splash_features::server::Server;

/// The state of one scenario.
#[derive(Debug, Default, cucumber::World)]
pub struct P1World {
    /// Evidence recorded by the assertion itself, before cleanup.
    pub observation: Option<super::receipt::Observation>,
    /// The scenario's scratch RustySplash home.
    pub home: Option<ScratchHome>,
    /// What could not be set up or observed, for the failing `Then` to show.
    pub notes: Vec<String>,
    /// Process ids the scenario saw and must not leave behind.
    pub recorded_pids: Vec<u32>,

    /// The golden fixture, or why it could not be read.
    pub golden: Option<Result<Vec<GoldenFrame>, String>>,
    /// The outcome of each client frame's decode and re-encode.
    pub round_trips: Vec<(String, RoundTrip)>,
    /// The decoded fields of each engine event frame, or the codec's error.
    pub events: BTreeMap<String, Result<Vec<Field>, String>>,

    /// The server the scenario started.
    pub server: Option<Server>,
    /// A client for that server.
    pub api: Option<ApiClient>,
    /// What the streamed chat completion carried.
    pub stream: Option<StreamSummary>,
    /// Python processes at or below the server while it served.
    pub python_below: Option<usize>,
    /// The engine process the scenario killed.
    pub killed_engine: Option<u32>,
    /// Original engine identity and PID at the subsequent readiness check.
    pub original_engine: Option<u32>,
    pub ready_engine: Option<u32>,
    /// Whether the server was ready again after the interrupted stream.
    pub ready_again: Option<bool>,
    /// What the unstreamed chat completion returned.
    pub completion: Option<CompletionSummary>,

    /// The host program the scenario started.
    pub host: Option<Host>,
    /// The host's `started` report.
    pub started: Option<Value>,
    /// The host's `generated` report.
    pub generated: Option<Value>,
    /// The host's `cancelled` report.
    pub cancelled: Option<Value>,
    /// Engine processes at or below the scenario's processes.
    pub engine_count: Option<usize>,
    /// Whether the engine was gone in time after the host was killed.
    pub engine_gone: Option<bool>,

    /// What the connection to the sidecar's port met, or why it was not tried.
    pub probe: Option<Result<ConnectOutcome, String>>,
    /// Whether the actual connection target matched the announced loopback socket.
    pub loopback_probe: bool,
}

impl P1World {
    /// Records something that could not be set up or observed.
    pub fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    /// The scenario's scratch home, created on first use.
    pub fn home_path(&mut self) -> Result<PathBuf, String> {
        if self.home.is_none() {
            self.home = Some(ScratchHome::create().map_err(|error| error.to_string())?);
        }
        self.home
            .as_ref()
            .map(|home| home.path().to_path_buf())
            .ok_or_else(|| "the scratch home is missing".to_owned())
    }

    /// The failure message of a `Then` whose observation is missing.
    pub fn missing(&self, what: &str) -> String {
        if self.notes.is_empty() {
            format!("{what} was not observed")
        } else {
            format!("{what} was not observed: {}", self.notes.join("; "))
        }
    }

    /// The engine process id of the host's `started` report.
    pub fn host_engine_pid(&self) -> Option<u32> {
        self.started
            .as_ref()
            .and_then(|report| splash_features::host::number_field(report, "engine_pid"))
            .and_then(|pid| u32::try_from(pid).ok())
    }

    /// Stops every process the scenario started or saw and removes its
    /// scratch home. Counts failed shutdowns even when cleanup succeeds.
    pub async fn clean_up(&mut self) -> usize {
        let mut failures = 0;
        if let Some(host) = self.host.take() {
            failures += host.stop().await;
        }
        if let Some(server) = self.server.take() {
            failures += server.stop().await;
        }
        for pid in std::mem::take(&mut self.recorded_pids) {
            if !procs::is_alive(pid) {
                continue;
            }
            failures += 1;
            let gone = procs::kill_process(pid).is_ok()
                && procs::wait_until_gone(pid, std::time::Duration::from_secs(10)).await;
            eprintln!("p1: recorded pid {pid} required forced cleanup, gone={gone}");
        }
        if let Some(home) = self.home.take()
            && let Err(error) = home.remove()
        {
            eprintln!("p1: {error}");
            failures += 1;
        }
        failures
    }
}
