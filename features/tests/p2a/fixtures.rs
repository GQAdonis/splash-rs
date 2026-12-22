//! Materialize only hash-checked reference bytes. A caller cannot ask this
//! map for an arbitrary file or mutate the independent source on disk.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use sha2::{Digest, Sha256};
use splash_features::fixtures::{engine_binary, model_dir, workspace_root};

use super::{Fault, Result};
use Fault::Blocked;

pub(super) const PHASE: &str = "phase-2a-chat-completions-parity";
pub(super) const MANIFEST: &str =
    "3279ec70d9348713c9a996bfa8209dce7856c4aa7fec0a0b204ae5be563d4884";
const INVALID: Fault = Blocked("reference identity mismatch");

pub struct Context {
    pub fixtures: Fixtures,
    pub scratch: PathBuf,
}

pub struct Fixtures(BTreeMap<String, Vec<u8>>);

pub fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

pub(super) fn hex(data: &[u8]) -> String {
    encode(sha256(data))
}

fn encode(bytes: [u8; 32]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(64), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

pub(super) fn hash_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).map_err(|_| INVALID)?;
    let mut digest = Sha256::new();
    let mut buf = vec![0; 256 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|_| INVALID)?;
        if n == 0 {
            return Ok(encode(digest.finalize().into()));
        }
        digest.update(buf.get(..n).ok_or(INVALID)?);
    }
}

pub(super) fn read(path: &Path, cap: u64) -> Result<Vec<u8>> {
    if path.canonicalize().map_err(|_| INVALID)? != path {
        return Err(INVALID);
    }
    let file = File::open(path).map_err(|_| INVALID)?;
    if !file.metadata().map_err(|_| INVALID)?.is_file() {
        return Err(INVALID);
    }
    bounded(file, cap)
}

fn bounded(file: File, cap: u64) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    file.take(cap + 1).read_to_end(&mut data).map_err(|_| INVALID)?;
    if data.len() as u64 > cap {
        return Err(INVALID);
    }
    Ok(data)
}

/// The trusted host authenticates the digest separately. Check protection
/// and read from the same descriptor, including on replay.
pub(super) fn immutable(path: &Path, cap: u64) -> Result<Vec<u8>> {
    if path.canonicalize().map_err(|_| INVALID)? != path {
        return Err(INVALID);
    }
    let file = File::open(path).map_err(|_| INVALID)?;
    let info = file.metadata().map_err(|_| INVALID)?;
    if !info.is_file() || info.nlink() != 1 || info.mode() & 0o7777 != 0o400 {
        return Err(INVALID);
    }
    bounded(file, cap)
}

pub(super) fn phase() -> PathBuf {
    workspace_root().join(".kbd-orchestrator/phases").join(PHASE)
}

fn verified(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = read(path, 8 << 20)?;
    if hex(&bytes) != expected {
        return Err(INVALID);
    }
    Ok(bytes)
}

fn field<'a>(json: &'a Value, key: &str) -> Result<&'a str> {
    json.pointer(key).and_then(Value::as_str).ok_or(INVALID)
}

impl Fixtures {
    pub fn bytes(&self, name: &str) -> Result<&[u8]> {
        self.0.get(name).map(Vec::as_slice).ok_or(INVALID)
    }

    pub fn json(&self, name: &str) -> Result<Value> {
        serde_json::from_slice(self.bytes(name)?).map_err(|_| INVALID)
    }

    pub(super) fn load() -> Result<Self> {
        let root = phase();
        let bytes = verified(&root.join("fixture-manifest.json"), MANIFEST)?;
        let manifest = serde_json::from_slice::<Value>(&bytes).map_err(|_| INVALID)?;
        let dir = root.join("fixtures");
        let index = verified(&dir.join("SHA256SUMS"), field(&manifest, "/bundle/sha256")?)?;
        let mut files = BTreeMap::new();
        for line in std::str::from_utf8(&index).map_err(|_| INVALID)?.lines() {
            let (hash, name) = line.split_once("  ./").ok_or(INVALID)?;
            if !Path::new(name).components().all(|c| matches!(c, Component::Normal(_))) {
                return Err(INVALID);
            }
            let member = verified(&dir.join(name), hash)?;
            if files.insert(name.to_owned(), member).is_some() {
                return Err(INVALID);
            }
        }
        files.insert("fixture-manifest.json".into(), bytes);
        let bundle = Self(files);
        let media = bundle.json("media/index.json")?;
        let listed = media.get("fileSha256").and_then(Value::as_object).ok_or(INVALID)?;
        for (file, hash) in listed {
            let actual = hex(bundle.bytes(&format!("media/{file}"))?);
            if Some(actual.as_str()) != hash.as_str() {
                return Err(INVALID);
            }
        }
        check_runtime(&manifest)?;
        Ok(bundle)
    }
}

// The reviewed small snapshot members use Git object IDs. Feed an already
// opened read-only descriptor. No worktree filters, writes or inherited Git
// environment, and no file contents in arguments or diagnostic output.
fn check_blob(path: &Path, expected: &str) -> Result<()> {
    let result = Command::new("/usr/bin/git")
        .env_clear()
        .current_dir("/")
        .args(["hash-object", "--stdin"])
        .stdin(File::open(path).map_err(|_| INVALID)?)
        .output()
        .map_err(|_| INVALID)?;
    if !result.status.success() || result.stdout != format!("{expected}\n").as_bytes() {
        return Err(INVALID);
    }
    Ok(())
}

fn check_runtime(manifest: &Value) -> Result<()> {
    let engine = engine_binary();
    for (path, key) in [
        (engine.clone(), "/engine/executableSha256"),
        (engine.with_file_name("splash.metallib"), "/engine/metalSha256"),
        (engine.with_file_name("host-step.metallib"), "/engine/hostStepSha256"),
    ] {
        if path.canonicalize().map_err(|_| INVALID)? != path
            || hash_file(&path)? != field(manifest, key)?
        {
            return Err(INVALID);
        }
    }

    let root = model_dir();
    let installed: Value = serde_json::from_slice(&read(&root.join("model.json"), 1 << 20)?)
        .map_err(|_| INVALID)?;
    if installed.get("sources") != manifest.pointer("/model/sources")
        || installed.get("vision_format") != manifest.pointer("/model/vision_format")
    {
        return Err(INVALID);
    }
    let files = manifest.pointer("/model/files").and_then(Value::as_object).ok_or(INVALID)?;
    for (name, hash) in files {
        let path = root.join(name);
        let entry = installed.get("files").and_then(|f| f.get(name)).ok_or(INVALID)?;
        let source = Path::new(field(entry, "/path")?);
        let actual = path.canonicalize().map_err(|_| INVALID)?;
        let expected = hash.as_str().ok_or(INVALID)?;
        if actual != source.canonicalize().map_err(|_| INVALID)?
            || field(entry, "/digest")? != expected
        {
            return Err(INVALID);
        }
        if expected.len() == 40 {
            check_blob(&actual, expected)?;
        } else if hash_file(&actual)? != expected {
            return Err(INVALID);
        }
    }
    let snapshot = root.join("config.json").read_link().map_err(|_| INVALID)?;
    check_blob(
        &snapshot.with_file_name("preprocessor_config.json"),
        field(manifest, "/model/processor/gitBlob")?,
    )
}
