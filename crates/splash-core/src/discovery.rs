//! The discovery record: which process runs an engine on this Mac, and where
//! its server listens.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use nix::errno::Errno;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use serde::{Deserialize, Serialize};

use crate::error::Error;
use crate::home::io_error;

/// The record's file name inside the home directory.
const RECORD_FILE: &str = "engine.json";

/// The record as `engine.json` holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    /// The id of the process that owns the engine.
    pub(crate) pid: u32,
    /// When that process wrote the record, in seconds since the Unix epoch.
    pub(crate) started_at: u64,
    /// The served model's id.
    pub(crate) model_id: String,
    /// The loopback address its server listens on, as `127.0.0.1:port`;
    /// absent for a host with no listener.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) address: Option<String>,
}

/// Where the record of `home` is.
pub(crate) fn path(home: &Path) -> PathBuf {
    home.join(RECORD_FILE)
}

/// The record of `home`, if there is one and its process is alive. A record
/// that cannot be parsed, or whose process is gone, is stale and reads as
/// `None`; the next managed start replaces it.
pub(crate) fn read_live(home: &Path) -> Result<Option<Record>, Error> {
    let path = path(home);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error("read", &path, &error)),
    };
    let Ok(record) = serde_json::from_slice::<Record>(&bytes) else {
        tracing::warn!(bytes = bytes.len(), "the discovery record is not valid and is ignored");
        return Ok(None);
    };
    if is_alive(record.pid) {
        Ok(Some(record))
    } else {
        tracing::info!(pid = record.pid, "the discovery record is stale");
        Ok(None)
    }
}

/// Whether a process with this id exists. A process of another user counts
/// as alive: the signal is refused, not unanswered.
fn is_alive(pid: u32) -> bool {
    let Ok(raw) = i32::try_from(pid) else {
        return false;
    };
    if raw <= 0 {
        return false;
    }
    match kill(Pid::from_raw(raw), None::<Signal>) {
        Ok(()) | Err(Errno::EPERM) => true,
        Err(_) => false,
    }
}

#[cfg(feature = "attach")]
impl Record {
    /// The recorded address, when there is one and it parses.
    pub(crate) fn socket_address(&self) -> Option<std::net::SocketAddr> {
        self.address.as_deref()?.parse().ok()
    }
}

#[cfg(feature = "managed")]
pub(crate) use owner::{remove_if_owned, write};

#[cfg(feature = "managed")]
mod owner {
    use std::fs;
    use std::path::Path;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{Record, path};
    use crate::error::Error;
    use crate::home::{create_dir, io_error, replace_file};

    impl Record {
        /// A record for this process, serving `model_id`, with no listener.
        pub(crate) fn for_this_process(model_id: &str) -> Self {
            let started_at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_secs());
            Self {
                pid: std::process::id(),
                started_at,
                model_id: model_id.to_owned(),
                address: None,
            }
        }
    }

    /// Writes `record` as the record of `home`, replacing any other.
    pub(crate) fn write(home: &Path, record: &Record) -> Result<(), Error> {
        create_dir(home).map_err(|error| io_error("create", home, &error))?;
        let path = path(home);
        let bytes = serde_json::to_vec(record).map_err(|_| Error::Internal {
            message: "the discovery record could not be encoded".to_owned(),
        })?;
        replace_file(&path, &bytes).map_err(|error| io_error("write", &path, &error))
    }

    /// Removes the record of `home` if it is still the one this process
    /// wrote. Best effort: a failure is logged and nothing else.
    pub(crate) fn remove_if_owned(home: &Path, written: &Record) {
        let path = path(home);
        let Ok(bytes) = fs::read(&path) else {
            return;
        };
        let Ok(current) = serde_json::from_slice::<Record>(&bytes) else {
            return;
        };
        if current.pid != written.pid || current.started_at != written.started_at {
            return;
        }
        if let Err(error) = fs::remove_file(&path) {
            tracing::warn!(error = %error.kind(), "the discovery record was not removed");
        }
    }
}
