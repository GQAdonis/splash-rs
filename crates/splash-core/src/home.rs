//! The RustySplash home directory and the private files in it.

use std::io;
use std::path::{Path, PathBuf};

use crate::error::Error;

/// The environment variable that names the home directory.
const HOME_VARIABLE: &str = "RUSTYSPLASH_HOME";
/// The home directory below the user's own, where the variable is unset.
const DEFAULT_HOME: &str = "Library/Application Support/RustySplash";

/// The home directory: `explicit`, else `RUSTYSPLASH_HOME`, else
/// `~/Library/Application Support/RustySplash`.
pub(crate) fn resolve(explicit: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }
    if let Some(path) = std::env::var_os(HOME_VARIABLE).filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(path));
    }
    let user_home = std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Error::Start {
            message: format!(
                "no home directory: set {HOME_VARIABLE}, or HOME for ~/{DEFAULT_HOME}"
            ),
        })?;
    Ok(PathBuf::from(user_home).join(DEFAULT_HOME))
}

/// Runs file or tokenizer work on the runtime's blocking pool.
pub(crate) async fn blocking<T, F>(work: F) -> Result<T, Error>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| Error::Internal {
            message: "a background task ended before it finished".to_owned(),
        })
}

/// An I/O failure on `path`, worded for the caller.
pub(crate) fn io_error(action: &str, path: &Path, error: &io::Error) -> Error {
    Error::Io {
        message: format!("cannot {action} {}: {error}", path.display()),
    }
}

#[cfg(feature = "managed")]
pub(crate) use private::{create_dir, replace_locked, write_temp};

#[cfg(feature = "managed")]
mod private {
    use std::fs::{self, DirBuilder, OpenOptions};
    use std::io::{self, Write};
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    use std::path::{Path, PathBuf};

    /// Only the user may enter the home directory.
    const DIRECTORY_MODE: u32 = 0o700;
    /// Only the user may read the files in it.
    const FILE_MODE: u32 = 0o600;

    /// Creates `dir` and its parents where they are missing.
    pub(crate) fn create_dir(dir: &Path) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(DIRECTORY_MODE)
            .create(dir)
    }

    /// Writes `bytes` to a new file beside `target`, mode 0600, and returns
    /// its path. The name carries this process's id, so two processes never
    /// write the same temporary file.
    pub(crate) fn write_temp(target: &Path, bytes: &[u8]) -> io::Result<PathBuf> {
        let mut name = target.as_os_str().to_owned();
        name.push(format!(".{}.tmp", std::process::id()));
        let temp = PathBuf::from(name);
        match fs::remove_file(&temp) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(FILE_MODE)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(temp)
    }

    /// Publish a complete record with its liveness lock already held.
    pub(crate) fn replace_locked(target: &Path, bytes: &[u8]) -> io::Result<fs::File> {
        let temp = write_temp(target, bytes)?;
        let publish = || -> io::Result<fs::File> {
            let file = OpenOptions::new().read(true).write(true).open(&temp)?;
            file.try_lock()?;
            fs::rename(&temp, target)?;
            Ok(file)
        };
        publish().inspect_err(|_| {
            let _ = fs::remove_file(&temp);
        })
    }
}
