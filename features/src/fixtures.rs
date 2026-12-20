//! Where the scenarios find what they drive, and the switches that break one
//! condition of a scenario for its negative control.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::error::SupportError;

/// Names the engine binary; `splash.metallib` is beside it.
pub const ENGINE_VARIABLE: &str = "SPLASH_P1_ENGINE";
/// Names the installed model directory.
pub const MODEL_DIR_VARIABLE: &str = "SPLASH_P1_MODEL_DIR";
/// Names the `rustysplashd` binary.
pub const SERVER_VARIABLE: &str = "SPLASH_P1_SERVER";
/// Names the address SIDE-2 probes in place of the non-loopback one.
pub const PROBE_ADDRESS_VARIABLE: &str = "SPLASH_P1_PROBE_ADDR";

/// PROTO-1 control: one byte of each fixture frame is flipped.
pub const SWITCH_GOLDEN_FLIP_BYTE: &str = "SPLASH_P1_GOLDEN_FLIP_BYTE";
/// ENG-1 control: the engine is not killed.
pub const SWITCH_SKIP_KILL: &str = "SPLASH_P1_SKIP_KILL";
/// LIB-1 control: the host opens a listening TCP socket.
pub const SWITCH_HOST_OPEN_LISTENER: &str = "SPLASH_P1_HOST_OPEN_LISTENER";
/// LIB-2 control: the host keeps its stream.
pub const SWITCH_SKIP_DROP: &str = "SPLASH_P1_SKIP_DROP";
/// LIB-3 control: the host is not killed.
pub const SWITCH_SKIP_HOST_EXIT: &str = "SPLASH_P1_SKIP_HOST_EXIT";
/// SIDE-1 control: no sidecar is started.
pub const SWITCH_SKIP_SIDECAR: &str = "SPLASH_P1_SKIP_SIDECAR";

const DEFAULT_ENGINE: &str = "/Volumes/T7/Projects/references/splash/build/splash";
const DEFAULT_MODEL_DIR: &str =
    "/Volumes/T7/Projects/references/splash/install/models/mlx-community/Qwen4-35B-A3B-4bit";
const DEFAULT_SERVER: &str = "target/debug/rustysplashd";
const GOLDEN_FIXTURE: &str = "vendor/splash/dev/tests/engine/protocol_golden.txt";
const EVIDENCE_DIRECTORY: &str = "target-evidence";

fn value_of(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

/// The workspace root: the parent of this package's directory.
#[must_use]
pub fn workspace_root() -> PathBuf {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    package.parent().unwrap_or(package).to_path_buf()
}

/// The engine binary: `SPLASH_P1_ENGINE`, or the reference build.
#[must_use]
pub fn engine_binary() -> PathBuf {
    value_of(ENGINE_VARIABLE).map_or_else(|| PathBuf::from(DEFAULT_ENGINE), PathBuf::from)
}

/// The model directory: `SPLASH_P1_MODEL_DIR`, or the installed 4-bit model.
#[must_use]
pub fn model_dir() -> PathBuf {
    value_of(MODEL_DIR_VARIABLE).map_or_else(|| PathBuf::from(DEFAULT_MODEL_DIR), PathBuf::from)
}

/// The server binary: `SPLASH_P1_SERVER`, or the workspace's debug build.
#[must_use]
pub fn server_binary() -> PathBuf {
    value_of(SERVER_VARIABLE).map_or_else(|| workspace_root().join(DEFAULT_SERVER), PathBuf::from)
}

/// Upstream's golden frames, read where the pinned engine source keeps them.
#[must_use]
pub fn golden_fixture() -> PathBuf {
    workspace_root().join(GOLDEN_FIXTURE)
}

/// The directory measured values are written to, inside this package.
#[must_use]
pub fn evidence_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(EVIDENCE_DIRECTORY)
}

/// Whether a negative-control switch is set to `1`.
#[must_use]
pub fn switch_on(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| value == "1")
}

/// The address SIDE-2 was told to probe, if any.
#[must_use]
pub fn probe_address_override() -> Option<String> {
    value_of(PROBE_ADDRESS_VARIABLE).map(|value| value.to_string_lossy().into_owned())
}

/// Checks that a file the scenarios start is there.
///
/// # Errors
///
/// [`SupportError::MissingFixture`] where `path` is not a file.
pub fn require_file(what: &'static str, path: &Path) -> Result<(), SupportError> {
    if path.is_file() {
        Ok(())
    } else {
        Err(SupportError::MissingFixture {
            what,
            path: path.to_path_buf(),
        })
    }
}
