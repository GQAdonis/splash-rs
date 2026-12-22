//! Private state shared by foreground and listener-free Managed exercises.
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::FutureExt;
use serde_json::Value;
use splash_features::{fixtures, procs};
use tokio::task::spawn_blocking;

use super::{Context, Fault, Result};

const PRIVATE: Fault = Fault::Blocked("private installation unavailable");
const PROCESS: Fault = Fault::Blocked("process observation unavailable");

pub struct Home {
    pub path: PathBuf,
    /// Independent reference for comparing actual frames in memory only.
    pub salt: u128,
}

fn create(path: PathBuf) -> Result<Home> {
    if !path.is_absolute() || !engines()?.is_empty() || listeners(std::process::id())? != 0 {
        return Err(Fault::Blocked("live exercise requires an isolated runner"));
    }
    fs::DirBuilder::new().mode(0o700).create(&path).map_err(|_| PRIVATE)?;
    if fs::metadata(&path).map_err(|_| PRIVATE)?.permissions().mode() & 0o777 != 0o700 {
        return Err(PRIVATE);
    }
    let mut bytes = [0; 16];
    File::open("/dev/urandom")
        .and_then(|mut file| file.read_exact(&mut bytes))
        .map_err(|_| PRIVATE)?;
    let salt = u128::from_le_bytes(bytes);
    if salt == 0 {
        return Err(PRIVATE);
    }
    OpenOptions::new().mode(0o600).write(true).create_new(true)
        .open(path.join("install-salt"))
        .and_then(|mut file| file.write_all(&bytes))
        .map_err(|_| PRIVATE)?;
    Ok(Home { path, salt })
}

/// The case owns the outer scratch directory even if setup itself fails.
/// The caller must await shutdown of its owner inside the callback.
pub async fn with_home<T>(
    context: &Context,
    run: impl AsyncFnOnce(&Home) -> Result<T>,
) -> Result<T> {
    let path = context.scratch.join("installation");
    let home = spawn_blocking(move || create(path)).await.map_err(|_| PRIVATE)??;
    let outcome = AssertUnwindSafe(async { run(&home).await }).catch_unwind().await;
    let effects = spawn_blocking(restore).await.unwrap_or(Err(PROCESS));
    let gone = if let Ok(Some(pid)) = effects {
        // An owned engine survived shutdown. Allow its supervisor to reap it.
        // Even successful emergency cleanup cannot turn this into a pass.
        procs::wait_until_gone(pid, Duration::from_secs(10)).await
    } else {
        true
    };
    let removed = spawn_blocking(move || {
        let absent = matches!(home.path.join("engine.json").try_exists(), Ok(false));
        let salt = fs::read(home.path.join("install-salt"));
        let lock = OpenOptions::new().read(true).write(true).open(home.path.join("engine.lock"));
        let unlocked = match lock {
            Ok(file) => file.try_lock().is_ok(),
            Err(error) => error.kind() == ErrorKind::NotFound,
        };
        let removed = fs::remove_dir_all(&home.path).is_ok();
        removed && absent && unlocked && salt.is_ok_and(|data| data == home.salt.to_le_bytes())
    }).await.map_err(|_| PRIVATE)?;
    if !gone {
        return Err(Fault::Fail("could not confirm engine reap"));
    }
    if effects?.is_some() || !removed {
        return Err(Fault::Fail("installation or engine cleanup failed"));
    }
    outcome.map_err(|_| Fault::Fail("interrupted installation exercise"))?
}

pub(super) fn publication(record: &Path) -> Result<Option<Value>> {
    match fs::read(record) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some)
            .map_err(|_| Fault::Fail("invalid discovery record")),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(PRIVATE),
    }
}

fn listeners(pid: u32) -> Result<usize> {
    procs::tcp_listener_count(pid).map_err(|_| PROCESS)
}

fn engines() -> Result<Vec<procs::ProcessEntry>> {
    let table = procs::process_table().map_err(|_| PROCESS)?;
    let binary = fixtures::engine_binary();
    Ok(table.into_iter().filter(|row| {
        Path::new(&row.executable).file_name() == binary.file_name()
            && row.arguments.split_whitespace().nth(1) == Some("serve-native")
    }).collect())
}

/// Independently check the PID reported by the public status operation.
pub async fn observe_engine(pid: u32) -> Result<()> {
    spawn_blocking(move || {
        let roots = [std::process::id()];
        let table = engines()?;
        let [worker] = table.as_slice() else {
            return Err(Fault::Fail("wrong live engine count"));
        };
        if worker.pid != pid || worker.parent != std::process::id()
            || procs::python_processes_below(&roots).map_err(|_| PROCESS)? != 0
            || listeners(pid)? != 0
        {
            return Err(Fault::Fail("wrong engine identity or isolation"));
        }
        Ok(())
    }).await.map_err(|_| PROCESS)?
}

fn restore() -> Result<Option<u32>> {
    let table = engines()?;
    if let [worker] = table.as_slice()
        && worker.parent == std::process::id()
        && worker.arguments.split_whitespace().next().map(Path::new)
            == Some(fixtures::engine_binary().as_path())
        && worker.arguments.split_whitespace().nth(2).map(Path::new)
            == Some(fixtures::model_dir().as_path())
    {
        procs::kill_process(worker.pid).map_err(|_| Fault::Fail("engine survived cleanup"))?;
        return Ok(Some(worker.pid));
    }
    if !table.is_empty() || listeners(std::process::id())? != 0 {
        return Err(Fault::Fail("engine or listener survived cleanup"));
    }
    Ok(None)
}
