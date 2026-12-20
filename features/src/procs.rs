//! What the process table says about the processes a scenario started, and
//! how they are stopped. Processes are found and signalled by the process ids
//! the scenario recorded, never by name.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use tokio::process::Child;

use crate::error::SupportError;

/// The argument the engine is started with.
const ENGINE_COMMAND: &str = "serve-native";
/// How often a wait looks at a process again.
const POLL: Duration = Duration::from_millis(200);
/// The daemon's 15-second shutdown bound plus two seconds to observe its exit.
const TERMINATE_GRACE: Duration = Duration::from_secs(17);
/// How long a process gets to disappear after SIGKILL.
const KILL_GRACE: Duration = Duration::from_secs(10);

/// One row of the process table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    /// The process id.
    pub pid: u32,
    /// The parent's process id.
    pub parent: u32,
    /// The executable, as `ps` names it.
    pub executable: String,
    /// The command line. It is matched against, never printed.
    pub arguments: String,
}

fn run(program: &'static str, arguments: &[&str]) -> Result<std::process::Output, SupportError> {
    Command::new(program)
        .args(arguments)
        .output()
        .map_err(|source| SupportError::Command { program, source })
}

fn successful(program: &'static str, arguments: &[&str]) -> Result<String, SupportError> {
    let output = run(program, arguments)?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(SupportError::CommandFailed {
            program,
            status: output.status.to_string(),
            stderr_bytes: output.stderr.len(),
        })
    }
}

/// Reads the process table with `ps`.
///
/// # Errors
///
/// [`SupportError::Command`] or [`SupportError::CommandFailed`] where `ps`
/// cannot be run or fails.
pub fn process_table() -> Result<Vec<ProcessEntry>, SupportError> {
    let names = successful("ps", &["-axo", "pid=,ppid=,comm="])?;
    let commands = successful("ps", &["-axo", "pid=,args="])?;
    let arguments: BTreeMap<u32, &str> = commands
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim_start().split_once(char::is_whitespace)?;
            Some((pid.parse().ok()?, rest.trim()))
        })
        .collect();
    Ok(names
        .lines()
        .filter_map(|line| {
            let (pid, rest) = line.trim_start().split_once(char::is_whitespace)?;
            let (parent, executable) = rest.trim_start().split_once(char::is_whitespace)?;
            let pid: u32 = pid.parse().ok()?;
            Some(ProcessEntry {
                pid,
                parent: parent.parse().ok()?,
                executable: executable.trim().to_owned(),
                arguments: arguments.get(&pid).copied().unwrap_or_default().to_owned(),
            })
        })
        .collect())
}

/// The rows of `table` that are `roots` or descend from one of them.
#[must_use]
pub fn tree_below<'table>(table: &'table [ProcessEntry], roots: &[u32]) -> Vec<&'table ProcessEntry> {
    let mut members: BTreeSet<u32> = roots.iter().copied().collect();
    loop {
        let before = members.len();
        for entry in table {
            if members.contains(&entry.parent) {
                members.insert(entry.pid);
            }
        }
        if members.len() == before {
            break;
        }
    }
    table
        .iter()
        .filter(|entry| members.contains(&entry.pid))
        .collect()
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// How many processes at or below `roots` have an executable whose name
/// contains `python`.
///
/// # Errors
///
/// The errors of [`process_table`].
pub fn python_processes_below(roots: &[u32]) -> Result<usize, SupportError> {
    let table = process_table()?;
    Ok(tree_below(&table, roots)
        .into_iter()
        .filter(|entry| file_name(&entry.executable).to_lowercase().contains("python"))
        .count())
}

/// The process ids at or below `roots` that run the engine binary as an
/// engine (`serve-native`).
///
/// # Errors
///
/// The errors of [`process_table`].
pub fn engine_processes_below(roots: &[u32], engine: &Path) -> Result<Vec<u32>, SupportError> {
    let engine_name = engine
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let table = process_table()?;
    Ok(tree_below(&table, roots)
        .into_iter()
        .filter(|entry| {
            file_name(&entry.executable) == engine_name
                && entry
                    .arguments
                    .split_whitespace()
                    .any(|argument| argument == ENGINE_COMMAND)
        })
        .map(|entry| entry.pid)
        .collect())
}

/// How many TCP sockets process `pid` listens on, as `lsof` reports.
///
/// # Errors
///
/// [`SupportError::Command`] where `lsof` cannot be run, and
/// [`SupportError::CommandFailed`] where it fails other than by finding
/// nothing.
pub fn tcp_listener_count(pid: u32) -> Result<usize, SupportError> {
    let pid_text = pid.to_string();
    let output = run(
        "lsof",
        &["-nP", "-a", "-p", &pid_text, "-iTCP", "-sTCP:LISTEN"],
    )?;
    let listed = String::from_utf8_lossy(&output.stdout);
    let count = listed.lines().filter(|line| line.contains("(LISTEN)")).count();
    // lsof ends with 1 and prints nothing where no socket matches.
    if output.status.success()
        || (output.status.code() == Some(1) && output.stdout.is_empty() && output.stderr.is_empty())
    {
        Ok(count)
    } else {
        Err(SupportError::CommandFailed {
            program: "lsof",
            status: output.status.to_string(),
            stderr_bytes: output.stderr.len(),
        })
    }
}

fn raw_pid(pid: u32) -> Option<Pid> {
    i32::try_from(pid).ok().filter(|raw| *raw > 0).map(Pid::from_raw)
}

/// Whether process `pid` exists. A process that ended and was not yet reaped
/// by its parent still exists.
#[must_use]
pub fn is_alive(pid: u32) -> bool {
    raw_pid(pid).is_some_and(|target| {
        matches!(kill(target, None::<Signal>), Ok(()) | Err(Errno::EPERM))
    })
}

/// Sends SIGKILL to process `pid`. A process that is already gone is not an
/// error.
///
/// # Errors
///
/// [`SupportError::Signal`] where the signal cannot be sent.
pub fn kill_process(pid: u32) -> Result<(), SupportError> {
    send(pid, Signal::SIGKILL, "SIGKILL")
}

fn send(pid: u32, signal: Signal, name: &'static str) -> Result<(), SupportError> {
    let Some(target) = raw_pid(pid) else {
        return Err(SupportError::Signal {
            pid,
            signal: name,
            reason: "not a process id".to_owned(),
        });
    };
    match kill(target, signal) {
        Ok(()) | Err(Errno::ESRCH) => Ok(()),
        Err(errno) => Err(SupportError::Signal {
            pid,
            signal: name,
            reason: errno.desc().to_owned(),
        }),
    }
}

/// Waits until process `pid` no longer exists, at most `limit`. Returns
/// whether it is gone.
pub async fn wait_until_gone(pid: u32, limit: Duration) -> bool {
    let deadline = tokio::time::Instant::now() + limit;
    loop {
        if !is_alive(pid) {
            return true;
        }
        if tokio::time::Instant::now() >= deadline {
            return false;
        }
        tokio::time::sleep(POLL).await;
    }
}

/// The process ids at or below `pid` right now. Take it before stopping a
/// process: what was below it is no longer below it once it has ended.
#[must_use]
pub fn tree_pids(pid: u32) -> Vec<u32> {
    process_table()
        .map(|table| {
            tree_below(&table, &[pid])
                .into_iter()
                .map(|entry| entry.pid)
                .collect()
        })
        .unwrap_or_else(|_| vec![pid])
}

/// Only judge exits requested by cleanup. LIB-3 deliberately kills its host,
/// and a rejected startup can already have ended before cleanup starts.
async fn terminate(child: &mut Child, pid: u32) -> bool {
    match child.try_wait() {
        Ok(Some(_)) => return true,
        Ok(None) => {}
        Err(error) => {
            eprintln!("p1: pid {pid} exit status unavailable ({:?})", error.kind());
            return false;
        }
    }
    if let Err(error) = send(pid, Signal::SIGTERM, "SIGTERM") {
        eprintln!("p1: {error}");
        return false;
    }
    // Child::wait is cancellation safe. On timeout the caller retains the
    // handle for forced cleanup and the failed shutdown stays observable.
    match tokio::time::timeout(TERMINATE_GRACE, child.wait()).await {
        Ok(Ok(status)) if status.success() => return true,
        Ok(Ok(status)) => eprintln!("p1: pid {pid} exited after SIGTERM with {status}"),
        Ok(Err(error)) => eprintln!("p1: pid {pid} wait failed ({:?})", error.kind()),
        Err(_) => eprintln!(
            "p1: pid {pid} did not exit within {} seconds of SIGTERM",
            TERMINATE_GRACE.as_secs()
        ),
    }
    false
}

/// Stops a scenario process and its descendants. Count shutdown failures
/// even when SIGKILL subsequently removes every process.
pub async fn stop_tree(child: &mut Child, pid: u32, tree: &[u32]) -> usize {
    let terminated = terminate(child, pid).await;
    let mut failures = usize::from(!terminated);
    if !terminated
        && child.id().is_some()
        && !matches!(tokio::time::timeout(KILL_GRACE, child.kill()).await, Ok(Ok(())))
    {
        eprintln!("p1: could not confirm forced cleanup of pid {pid}");
    }
    for other in tree.iter().copied().filter(|other| *other != pid) {
        if is_alive(other) {
            failures += 1;
            let gone = kill_process(other).is_ok() && wait_until_gone(other, KILL_GRACE).await;
            eprintln!("p1: descendant pid {other} required forced cleanup, gone={gone}");
        }
    }
    failures
}
