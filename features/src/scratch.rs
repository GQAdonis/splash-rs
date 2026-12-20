//! A scratch RustySplash home for one scenario.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::SupportError;

/// A fresh directory under the system's temporary directory, given to every
/// process of one scenario as `RUSTYSPLASH_HOME`.
#[derive(Debug)]
pub struct ScratchHome {
    path: PathBuf,
}

impl ScratchHome {
    /// Creates the directory.
    ///
    /// # Errors
    ///
    /// [`SupportError::Write`] where the directory cannot be created.
    pub fn create() -> Result<Self, SupportError> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let name = format!("rustysplash-p1-{}-{nanos}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).map_err(|source| SupportError::Write {
            path: path.clone(),
            source,
        })?;
        Ok(Self { path })
    }

    /// The directory.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Removes the directory and what the scenario's processes left in it.
    ///
    /// # Errors
    ///
    /// [`SupportError::Write`] where it cannot be removed.
    pub fn remove(self) -> Result<(), SupportError> {
        std::fs::remove_dir_all(&self.path).map_err(|source| SupportError::Write {
            path: self.path,
            source,
        })
    }
}
