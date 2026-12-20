//! A `rustysplashd` process a scenario starts, waits for and stops.

use std::net::{SocketAddr, TcpListener};
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdin, Command};

use crate::error::SupportError;
use crate::fixtures;
use crate::http::ApiClient;
use crate::procs;

/// How long a sidecar gets to print its address.
const ADDRESS_LIMIT: Duration = Duration::from_secs(60);
/// How often readiness is asked for.
const READY_POLL: Duration = Duration::from_millis(500);
/// How long a server gets to load the model and report ready.
pub const READY_LIMIT: Duration = Duration::from_secs(600);

/// How the server is started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerKind {
    /// A plain server on a port the scenario chose.
    Plain,
    /// A sidecar: it chooses its port, prints it and ends when its standard
    /// input closes.
    Sidecar,
}

/// A running `rustysplashd`.
#[derive(Debug)]
pub struct Server {
    child: Child,
    pid: u32,
    address: SocketAddr,
    /// Kept open: a sidecar ends when it closes.
    stdin: Option<ChildStdin>,
}

fn free_loopback_port() -> Result<u16, SupportError> {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|_| SupportError::Blocked {
            reason: "no free loopback port could be found".to_owned(),
        })
}

impl Server {
    /// Starts the server with `home` as its RustySplash home, the engine and
    /// the model the fixtures name, and returns once its address is known.
    /// The model is not loaded yet: see [`Server::wait_ready`].
    ///
    /// # Errors
    ///
    /// [`SupportError::MissingFixture`] where the server or the engine binary
    /// is absent, [`SupportError::Spawn`] where the server cannot be started
    /// and [`SupportError::Exited`], [`SupportError::TimedOut`] or
    /// [`SupportError::Line`] where a sidecar does not print its address.
    pub async fn start(home: &Path, kind: ServerKind) -> Result<Self, SupportError> {
        let binary = fixtures::server_binary();
        let engine = fixtures::engine_binary();
        fixtures::require_file("the rustysplashd binary", &binary)?;
        fixtures::require_file("the engine binary", &engine)?;
        let mut command = Command::new(&binary);
        command
            .arg("--home")
            .arg(home)
            .arg("--engine-binary")
            .arg(&engine)
            .arg("--model")
            .arg(fixtures::model_dir())
            .env("RUSTYSPLASH_HOME", home)
            .env_remove("RUSTYSPLASH_CONFIG")
            .env_remove("RUSTYSPLASH_SERVER_PORT")
            .stderr(Stdio::inherit())
            .kill_on_drop(true);
        let planned = match kind {
            ServerKind::Plain => {
                let port = free_loopback_port()?;
                command
                    .arg("--port")
                    .arg(port.to_string())
                    .stdin(Stdio::null())
                    .stdout(Stdio::null());
                Some(SocketAddr::from(([127, 0, 0, 1], port)))
            }
            ServerKind::Sidecar => {
                command
                    .arg("--sidecar")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped());
                None
            }
        };
        let mut child = command.spawn().map_err(|source| SupportError::Spawn {
            program: binary,
            source,
        })?;
        let pid = child.id().ok_or(SupportError::Pipes {
            process: "rustysplashd",
        })?;
        let stdin = child.stdin.take();
        let address = match planned {
            Some(address) => address,
            None => announced_address(&mut child).await?,
        };
        Ok(Self {
            child,
            pid,
            address,
            stdin,
        })
    }

    /// The server's process id.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// The address the server listens on.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The server's exit status, if it has ended.
    pub fn exit_status(&mut self) -> Option<String> {
        match self.child.try_wait() {
            Ok(Some(status)) => Some(status.to_string()),
            Ok(None) => None,
            Err(error) => Some(format!("unknown ({:?})", error.kind())),
        }
    }

    /// Waits until `GET /ready` answers 200, at most `limit`.
    ///
    /// # Errors
    ///
    /// [`SupportError::Exited`] as soon as the server has ended and
    /// [`SupportError::TimedOut`] where it is not ready in time.
    pub async fn wait_ready(
        &mut self,
        client: &ApiClient,
        limit: Duration,
    ) -> Result<(), SupportError> {
        let deadline = tokio::time::Instant::now() + limit;
        loop {
            if let Some(status) = self.exit_status() {
                return Err(SupportError::Exited {
                    process: "rustysplashd",
                    expected: "it was ready".to_owned(),
                    status,
                });
            }
            if matches!(client.ready_status().await, Ok(200)) {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(SupportError::TimedOut {
                    process: "rustysplashd",
                    expected: "answered 200 on /ready".to_owned(),
                    seconds: limit.as_secs(),
                });
            }
            tokio::time::sleep(READY_POLL).await;
        }
    }

    /// Stops the server and its descendants. Returns the number of shutdown
    /// failures, including any that required forced cleanup.
    pub async fn stop(mut self) -> usize {
        let tree = procs::tree_pids(self.pid);
        let failures = procs::stop_tree(&mut self.child, self.pid, &tree).await;
        drop(self.stdin.take());
        failures
    }
}

/// Reads the one line a sidecar prints once it listens.
async fn announced_address(child: &mut Child) -> Result<SocketAddr, SupportError> {
    let stdout = child.stdout.take().ok_or(SupportError::Pipes {
        process: "rustysplashd",
    })?;
    let mut line = String::new();
    let read = tokio::time::timeout(ADDRESS_LIMIT, BufReader::new(stdout).read_line(&mut line)).await;
    match read {
        Err(_) => Err(SupportError::TimedOut {
            process: "rustysplashd",
            expected: "printed its address".to_owned(),
            seconds: ADDRESS_LIMIT.as_secs(),
        }),
        Ok(Ok(bytes)) if bytes > 0 => serde_json::from_str::<Value>(line.trim())
            .ok()
            .and_then(|document| document.get("address")?.as_str()?.parse().ok())
            .ok_or(SupportError::Line {
                process: "rustysplashd",
                bytes,
            }),
        Ok(_) => {
            let status = match tokio::time::timeout(Duration::from_secs(5), child.wait()).await {
                Ok(Ok(status)) => status.to_string(),
                _ => "unknown".to_owned(),
            };
            Err(SupportError::Exited {
                process: "rustysplashd",
                expected: "it printed its address".to_owned(),
                status,
            })
        }
    }
}
