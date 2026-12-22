//! One real standalone UAR per job. Supervised mode suppresses shared stdio
//! MCP transports at this pin. Standalone mode keeps the admin catalog and
//! authenticates the client with a short-lived, job-specific bearer instead.
mod installation;

use std::fs;
use std::net::{Ipv4Addr, SocketAddr};
use std::os::unix::fs::DirBuilderExt as _;
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use futures::FutureExt as _;
use nix::errno::Errno;
use nix::sys::signal::{Signal, kill, killpg};
use nix::unistd::Pid;
use serde_json::Value;
use tokio::io::{self, AsyncBufReadExt as _, AsyncReadExt as _, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, ChildStdout, Command};
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::{Fault, Result};
use installation::{Credentials, Installation};

const START: Fault = Fault::Blocked("isolated UAR startup unavailable");
const ROUTE: Fault = Fault::Fail("wrong UAR provider route");
const CLEANUP: Fault = Fault::Blocked("UAR cleanup requires reconciliation");

pub(super) async fn prerequisites() -> Result<()> {
    spawn_blocking(|| {
        let installation = Installation::open()?;
        let first = installation.credentials(0)?;
        let second = installation.credentials(1)?;
        if first.secret == second.secret || first.token == second.token || first.admin == second.admin {
            return Err(Fault::Blocked("reused UAR job credentials"));
        }
        Ok(())
    }).await.map_err(|_| START)?
}

pub(super) async fn with_uar<T>(
    job_dir: &Path,
    index: usize,
    provider: SocketAddr,
    model: &str,
    run: impl AsyncFnOnce(SocketAddr, &str) -> Result<T>,
) -> Result<T> {
    if !provider.ip().is_loopback() || provider.port() == 0 || model.is_empty() || index > 1 {
        return Err(START);
    }
    let work = job_dir.join("uar");
    let path = work.clone();
    spawn_blocking(move || fs::DirBuilder::new().mode(0o700).create(path))
        .await.map_err(|_| START)?.map_err(|_| START)?;
    let scope = launch(&work, index, provider, model, run);
    let outcome = AssertUnwindSafe(scope).catch_unwind().await;
    spawn_blocking(move || {
        fs::remove_dir_all(&work).map_err(|_| CLEANUP)?;
        if work.try_exists().map_err(|_| CLEANUP)? {
            return Err(CLEANUP);
        }
        Ok(())
    }).await.map_err(|_| CLEANUP)??;
    outcome.map_err(|_| CLEANUP)?
}

async fn launch<T>(
    work: &Path,
    index: usize,
    provider: SocketAddr,
    model: &str,
    run: impl AsyncFnOnce(SocketAddr, &str) -> Result<T>,
) -> Result<T> {
    let url = format!("http://{provider}/v1");
    let path = work.to_owned();
    let endpoint = url.clone();
    let id = model.to_owned();
    let (binary, credentials) = spawn_blocking(move || {
        let installation = Installation::open()?;
        let auth = installation.configure(&path, index, &endpoint, &id)?;
        Ok::<_, Fault>((installation.binary, auth))
    }).await.map_err(|_| START)??;
    let mut child = Command::new(binary)
        .args(["--config", "config.yaml", "--strict-config"])
        .current_dir(work)
        .env_clear()
        .env("HOME", work.join("home"))
        .env("TMPDIR", work.join("tmp"))
        .env("UAR_BUILTIN_SKILLS_DIR", work.join("empty"))
        .env("UAR_LOCAL_ONLY", "true")
        .env("UAR_LIFECYCLE_STDOUT", "1")
        .env("RUST_LOG", "off")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true)
        .spawn().map_err(|_| START)?;
    let mut address = None;
    let mut drain = None;
    let exercise = async {
        let mut stdout = BufReader::new(child.stdout.take().ok_or(START)?);
        let pid = child.id().ok_or(START)?;
        // A timed-out readiness read retires the whole process. No second
        // reader or retry can consume a partial record.
        let addr = timeout(Duration::from_secs(90), ready(&mut stdout, pid))
            .await.map_err(|_| START)??;
        address = Some(addr);
        drain = Some(tokio::spawn(async move {
            io::copy(&mut stdout, &mut io::sink()).await
        }));
        verify_route(addr, &credentials, &url, model).await?;
        run(addr, &credentials.token).await
    };
    let result = AssertUnwindSafe(exercise).catch_unwind().await;
    let stopped = shutdown(child).await;
    if let Some(mut task) = drain {
        match timeout(Duration::from_secs(2), &mut task).await {
            Ok(Ok(Ok(_))) => {}
            Ok(_) => return Err(CLEANUP),
            Err(_) => {
                task.abort();
                let _ = task.await;
                return Err(CLEANUP);
            }
        }
    }
    stopped?;
    if let Some(addr) = address {
        match timeout(Duration::from_secs(2), TcpStream::connect(addr)).await {
            Ok(Err(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => {}
            _ => return Err(CLEANUP),
        }
    }
    result.map_err(|_| Fault::Fail("UAR collector interrupted"))?
}

async fn ready(stdout: &mut BufReader<ChildStdout>, pid: u32) -> Result<SocketAddr> {
    let mut input = stdout.take(64 * 1024);
    let mut line = Vec::new();
    loop {
        line.clear();
        input.read_until(b'\n', &mut line).await.map_err(|_| START)?;
        let record = line.strip_suffix(b"\n").ok_or(START)?;
        if let Some(bytes) = record.strip_prefix(b"UAR_READY:") {
            let value: Value = serde_json::from_slice(bytes).map_err(|_| START)?;
            let port = value.get("port").and_then(Value::as_u64)
                .and_then(|p| u16::try_from(p).ok()).filter(|&p| p != 0).ok_or(START)?;
            if value.get("version").and_then(Value::as_u64) != Some(1)
                || value.get("process_id").and_then(Value::as_u64) != Some(u64::from(pid))
                || value.get("config_file").and_then(Value::as_str) != Some("config.yaml")
            {
                return Err(START);
            }
            return Ok(SocketAddr::from((Ipv4Addr::LOCALHOST, port)));
        }
    }
}

async fn verify_route(addr: SocketAddr, auth: &Credentials, url: &str, model: &str) -> Result<()> {
    let mut response = reqwest::Client::builder()
        .no_proxy().redirect(reqwest::redirect::Policy::none()).retry(reqwest::retry::never())
        .timeout(Duration::from_secs(10)).build().map_err(|_| START)?
        .get(format!("http://{addr}/api/uar/providers"))
        .bearer_auth(&auth.token)
        .header("x-uar-admin-key", auth.admin.as_str())
        .send().await.map_err(|_| START)?;
    if response.status().as_u16() != 200 {
        return Err(Fault::Blocked("UAR provider authority unavailable"));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| START)? {
        if bytes.len().saturating_add(chunk.len()) > 64 * 1024 {
            return Err(START);
        }
        bytes.extend_from_slice(&chunk);
    }
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| START)?;
    let single = |key: &str| data.pointer(key).and_then(Value::as_array).is_some_and(|v| v.len() == 1);
    let field = |key: &str| data.pointer(key).and_then(Value::as_str);
    if !single("/providers") || !single("/providers/0/models")
        || field("/default_id") != Some("rustysplash")
        || field("/providers/0/id") != Some("rustysplash")
        || field("/providers/0/base_url") != Some(url)
        || field("/providers/0/protocol") != Some("chat")
        || field("/providers/0/default_model") != Some(model)
        || field("/providers/0/models/0/id") != Some(model)
        || data.pointer("/providers/0/enabled").and_then(Value::as_bool) != Some(true)
        || data.pointer("/providers/0/models/0/enabled").and_then(Value::as_bool) != Some(true)
    {
        return Err(ROUTE);
    }
    Ok(())
}

async fn shutdown(mut child: Child) -> Result<()> {
    // SIGTERM lets UAR shut its MCP transports down and reap its own children.
    // Signal the private group only while the unreaped leader pins its ID.
    let Some(pid) = child.id().and_then(|id| i32::try_from(id).ok()).map(Pid::from_raw) else {
        let _ = child.kill().await;
        return Err(CLEANUP);
    };
    if kill(pid, Signal::SIGTERM).is_ok()
        && let Ok(Ok(status)) = timeout(Duration::from_secs(20), child.wait()).await
    {
        return if status.success() && killpg(pid, None) == Err(Errno::ESRCH) {
            Ok(())
        } else {
            Err(CLEANUP)
        };
    }
    if killpg(pid, Signal::SIGKILL).is_err() {
        let _ = child.start_kill();
    }
    // Even a failed signal may mean the leader exited. Always attempt to
    // collect its status, and never certify a forced shutdown as clean.
    let _ = timeout(Duration::from_secs(5), child.wait()).await;
    Err(CLEANUP)
}
