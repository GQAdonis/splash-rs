//! Where the engine binary and its Metal library are.

use std::path::{Path, PathBuf};

use crate::error::Error;

/// The engine binary's name beside the host executable.
const ENGINE_FILE: &str = "splash";
/// The Metal library the engine loads from beside itself.
const METALLIB_FILE: &str = "splash.metallib";

/// Use the host's resolved path or `splash` beside the host executable.
/// An invalid explicit path is an error. Require `splash.metallib` beside the binary.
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
        return existing(path.to_path_buf());
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|executable| executable.parent().map(|dir| dir.join(ENGINE_FILE)));
    existing(beside.ok_or_else(|| Error::Start {
        message: "no engine path was configured and the host executable's directory is unknown"
            .to_owned(),
    })?)
}

fn existing(path: PathBuf) -> Result<PathBuf, Error> {
    if path.is_file() {
        Ok(path)
    } else {
        Err(Error::Start {
            message: format!("the engine binary was not found at {}", path.display()),
        })
    }
}
