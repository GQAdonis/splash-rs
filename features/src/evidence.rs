//! Measured values a scenario leaves for the phase record.

use std::path::PathBuf;

use serde_json::Value;

use crate::error::SupportError;
use crate::fixtures;

/// Writes `document` as `<name>.json` in the evidence directory, creating
/// the directory, and returns the file's path.
///
/// # Errors
///
/// [`SupportError::Write`] where the directory or the file cannot be written.
pub fn write(name: &str, document: &Value) -> Result<PathBuf, SupportError> {
    let directory = fixtures::evidence_dir();
    std::fs::create_dir_all(&directory).map_err(|source| SupportError::Write {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{name}.json"));
    std::fs::write(&path, format!("{document:#}\n")).map_err(|source| SupportError::Write {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}
