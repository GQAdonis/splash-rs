//! Measured values a scenario leaves for the phase record.

use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

use serde_json::Value;

use crate::error::SupportError;
use crate::fixtures;

/// Create one document in the boundary runner's command directory.
///
/// # Errors
///
/// Returns an error for a missing directory, an existing receipt or a failed write.
pub fn write(name: &str, document: &Value) -> Result<PathBuf, SupportError> {
    let directory = fixtures::evidence_dir().ok_or_else(|| SupportError::Blocked {
        reason: "missing absolute evidence directory".to_owned(),
    })?;
    let path = directory.join(format!("{name}.json"));
    File::create_new(&path)
        .and_then(|mut file| {
            writeln!(file, "{document:#}")?;
            file.sync_all()
        })
        .map_err(|source| SupportError::Write {
            path: path.clone(),
            source,
        })?;
    Ok(path)
}
