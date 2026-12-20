//! The engine's status document.
//!
//! `Status.cpp` in the engine writes one JSON object. Its top-level keys
//! include `schema_version` (number), `ready` (boolean),
//! `maximum_context_tokens` (number), `thermal_state` (string), `memory_plan`
//! (object), `weights` (object) and `active_requests` (array of objects). The
//! contents of the nested values have not been observed from a running engine,
//! so they are kept as untyped JSON.

use std::collections::BTreeMap;
use std::fmt;

use bytes::Bytes;
use serde::Deserialize;
use serde_json::Value;

use crate::error::ProtocolError;
use crate::limits::STATUS_SCHEMA_VERSION;

/// The top-level keys Phase 1 reads. Every one is optional; every other
/// top-level key is kept in `other`.
#[derive(Clone, PartialEq, Default, Deserialize)]
pub struct StatusView {
    /// The document's schema version; the engine at the pin writes 8.
    #[serde(default)]
    pub schema_version: Option<u32>,
    /// Whether the engine reports itself ready.
    #[serde(default)]
    pub ready: Option<bool>,
    /// The context the engine serves, in tokens.
    #[serde(default)]
    pub maximum_context_tokens: Option<u64>,
    /// The requests the engine holds; an array of objects at the pin.
    #[serde(default)]
    pub active_requests: Option<Value>,
    /// The state of the weights; an object with `released` and `restoring` at the pin.
    #[serde(default)]
    pub weights: Option<Value>,
    /// The memory plan; an object at the pin.
    #[serde(default)]
    pub memory_plan: Option<Value>,
    /// The host's thermal state, as the engine names it.
    #[serde(default)]
    pub thermal_state: Option<String>,
    /// Every other top-level key, unchanged.
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

impl fmt::Debug for StatusView {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StatusView")
            .field("schema_version", &self.schema_version)
            .field("ready", &self.ready)
            .field("maximum_context_tokens", &self.maximum_context_tokens)
            .finish_non_exhaustive()
    }
}

/// A status document: the raw JSON and the typed view of it.
///
/// `Debug` prints the raw JSON's length and the view.
#[derive(Clone, PartialEq)]
pub struct StatusDocument {
    raw: Bytes,
    view: StatusView,
}

impl StatusDocument {
    /// Parses a status document, keeping the bytes exactly as given.
    ///
    /// # Errors
    ///
    /// Returns an invalid-status-JSON error, with the position of the fault
    /// and none of the text, when the bytes are not a JSON object or a key the
    /// view types has another type.
    pub fn parse(raw: Bytes) -> Result<Self, ProtocolError> {
        let view = serde_json::from_slice::<StatusView>(&raw).map_err(|error| {
            ProtocolError::InvalidStatusJson {
                line: error.line(),
                column: error.column(),
            }
        })?;
        Ok(Self { raw, view })
    }

    /// Returns the JSON exactly as the engine wrote it.
    #[must_use]
    pub fn raw(&self) -> &Bytes {
        &self.raw
    }

    /// Returns the typed view.
    #[must_use]
    pub fn view(&self) -> &StatusView {
        &self.view
    }

    /// Returns whether the document names the schema version this codec was
    /// written against.
    #[must_use]
    pub fn has_expected_schema(&self) -> bool {
        self.view.schema_version == Some(STATUS_SCHEMA_VERSION)
    }
}

impl fmt::Debug for StatusDocument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StatusDocument")
            .field("raw_len", &self.raw.len())
            .field("view", &self.view)
            .finish()
    }
}
