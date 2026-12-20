//! Where the engine binary and its Metal library are.

use std::path::{Path, PathBuf};

use crate::error::Error;

/// The environment variable that names the engine binary.
const ENGINE_VARIABLE: &str = "RUSTYSPLASH_ENGINE";
/// The engine binary's name beside the host executable.
const ENGINE_FILE: &str = "splash";
/// The Metal library the engine loads from beside itself.
const METALLIB_FILE: &str = "splash.metallib";

/// The engine binary: `explicit`, else `RUSTYSPLASH_ENGINE`, else a file
/// named `splash` beside the host executable. The first source that is set
/// decides; a path it names that is not a file is an error, not a reason to
/// look further. `splash.metallib` must be beside the binary.
pub(crate) fn engine_binary(explicit: Option<&Path>) -> Result<PathBuf, Error> {
    let binary = find_binary(explicit)?;
    let metallib = binary
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(METALLIB_FILE);
    if !metallib.is_file() {
        return Err(Error::Start {
            message: format!(
                "the engine's Metal library was not found at {}",
                metallib.display()
            ),
        });
    }
    Ok(binary)
}

fn find_binary(explicit: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(path) = explicit {
        return existing(path.to_path_buf(), "the configured engine path");
    }
    if let Some(path) = std::env::var_os(ENGINE_VARIABLE).filter(|value| !value.is_empty()) {
        return existing(PathBuf::from(path), ENGINE_VARIABLE);
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(|dir| dir.join(ENGINE_FILE)));
    match beside {
        Some(path) if path.is_file() => Ok(path),
        Some(path) => Err(Error::Start {
            message: format!(
                "no engine binary: no engine path was configured, {ENGINE_VARIABLE} is not set \
                 and {} does not exist",
                path.display()
            ),
        }),
        None => Err(Error::Start {
            message: format!(
                "no engine binary: no engine path was configured, {ENGINE_VARIABLE} is not set \
                 and the host executable's directory is unknown"
            ),
        }),
    }
}

fn existing(path: PathBuf, source: &str) -> Result<PathBuf, Error> {
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::Start {
            message: format!(
                "the engine binary was not found at {} (from {source})",
                path.display()
            ),
        })
    }
}
