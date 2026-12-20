//! The discovery record: which process runs an engine on this Mac, and where
//! its server listens.

use std::fs::{File, TryLockError};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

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

/// Read the exact inode the owner published. Checking only engine.lock here
/// could mistake a stale address for the next owner's during acquisition.
pub(crate) fn read_live(home: &Path) -> Result<Option<Record>, Error> {
    let path = path(home);
    let mut file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_error("read", &path, &error)),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| io_error("read", &path, &error))?;
    match file.try_lock_shared() {
        Ok(()) => return Ok(None),
        Err(TryLockError::WouldBlock) => {}
        Err(TryLockError::Error(error)) => return Err(io_error("lock", &path, &error)),
    }
    let Ok(record) = serde_json::from_slice::<Record>(&bytes) else {
        tracing::warn!(bytes = bytes.len(), "the discovery record is not valid and is ignored");
        return Ok(None);
    };
    Ok(Some(record))
}

#[cfg(feature = "attach")]
impl Record {
    /// The recorded address, when there is one and it parses.
    pub(crate) fn socket_address(&self) -> Option<std::net::SocketAddr> {
        self.address.as_deref()?.parse().ok()
    }
}

#[cfg(feature = "managed")]
pub(crate) use owner::{Owner, try_claim};

#[cfg(feature = "managed")]
mod owner {
    use std::fs::{self, File, OpenOptions, TryLockError};
    use std::os::unix::fs::OpenOptionsExt;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::{Record, path};
    use crate::error::Error;
    use crate::home::{create_dir, io_error, replace_locked};

    /// This file is never renamed or removed. Only its exclusive owner may
    /// publish a record or launch a process. Contention is not an I/O error.
    pub(crate) fn try_claim(home: &Path) -> Result<Option<File>, Error> {
        create_dir(home).map_err(|error| io_error("create", home, &error))?;
        let lock = home.join("engine.lock");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&lock)
            .map_err(|error| io_error("open", &lock, &error))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(io_error("lock", &lock, &error)),
        }
    }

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

    fn write(home: &Path, record: &Record) -> Result<File, Error> {
        let path = path(home);
        let bytes = serde_json::to_vec(record).map_err(|_| Error::Internal {
            message: "the discovery record could not be encoded".to_owned(),
        })?;
        replace_locked(&path, &bytes).map_err(|error| io_error("write", &path, &error))
    }

    /// Field order makes the record stale before a successor can acquire
    /// engine.lock. The supervisor also holds the latter until teardown.
    pub(crate) struct Owner {
        pub(crate) home: PathBuf,
        record: Record,
        _publication: File,
        pub(crate) lock: Arc<File>,
    }

    impl Owner {
        pub(crate) fn new(home: PathBuf, lock: File, model_id: &str) -> Result<Self, Error> {
            let record = Record::for_this_process(model_id);
            let publication = write(&home, &record)?;
            Ok(Self {
                home,
                record,
                _publication: publication,
                lock: Arc::new(lock),
            })
        }

        pub(crate) fn publish(&mut self, address: String) -> Result<(), Error> {
            self.record.address = Some(address);
            self._publication = write(&self.home, &self.record)?;
            Ok(())
        }

        pub(crate) fn remove(self) {
            if let Err(error) = fs::remove_file(path(&self.home)) {
                tracing::warn!(error = %error.kind(), "the discovery record was not removed");
            }
        }
    }
}
