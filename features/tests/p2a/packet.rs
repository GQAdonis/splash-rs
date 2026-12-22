//! Trust the authorized host for signed KBD resolution and external
//! prerequisites. Authenticate its input file out of band, then compare
//! locally observable inputs again before dispatch and on paired control.
use std::env;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};
use splash_features::fixtures::workspace_root;

use super::fixtures::{self, MANIFEST, PHASE, hash_file, hex, read};
use super::{CASES, Case, Fault, Result, evidence};

const INVALID: Fault = Fault::Blocked("packet identity mismatch");

pub(super) struct Packet {
    pub case: &'static Case,
    pub command: String,
    pub dir: PathBuf,
    pub identity: Value,
    pub argv: Value,
    pub reasons: Vec<String>,
    pub parent: Option<String>,
}

fn variable(name: &str) -> Result<String> {
    env::var(name).map_err(|_| INVALID)
}

fn digest(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn input(inputs: &Value, key: &str) -> Result<String> {
    inputs.get(key).and_then(Value::as_str).filter(|s| digest(s))
        .map(str::to_owned).ok_or(INVALID)
}

fn contract(inputs: &Value) -> Result<Value> {
    let bytes = read(&fixtures::phase().join("adopted-contract.json"), 4 << 20)?;
    if hex(&bytes) != input(inputs, "contract_file")? {
        return Err(INVALID);
    }
    let contract: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    let expected = input(inputs, "contract")?;
    let revision = inputs.get("binding_revision").and_then(Value::as_u64).ok_or(INVALID)?;
    let decision = format!("contract-adoption-{PHASE}-{}", expected.get(..8).ok_or(INVALID)?);
    if revision < 2
        || contract.pointer("/identity/phaseId").and_then(Value::as_str) != Some(PHASE)
        || contract.pointer("/identity/contractDigest").and_then(Value::as_str) != Some(expected.as_str())
        || contract.pointer("/identity/planRevision").and_then(Value::as_u64).is_none()
        || inputs.get("adoption").and_then(Value::as_str) != Some(decision.as_str())
    {
        return Err(INVALID);
    }
    // Completion can advance the signed binding, never redefine an oracle
    // or change this target's packet without a corresponding implementation.
    let original: Value = serde_json::from_slice(include_bytes!(
        "../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/adopted/474b8271a5223365cd0b8624fe1e129f1c5f59812dd6971ab42ccc2dba4f82fe.json"
    )).map_err(|_| INVALID)?;
    for key in ["/scenarioMatrix", "/boundaryPacket/commands", "/identity/projectId", "/identity/runId"] {
        if contract.pointer(key) != original.pointer(key) {
            return Err(INVALID);
        }
    }
    Ok(contract)
}

fn binding(run: &str, name: &str, inputs: &Value, contract: &Value) -> Result<Value> {
    let exe = env::current_exe().and_then(fs::canonicalize).map_err(|_| INVALID)?;
    let deps = exe.parent().filter(|dir| dir.ends_with("target/debug/deps")).ok_or(INVALID)?;
    let debug = deps.parent().ok_or(INVALID)?;
    let root = workspace_root();
    for (key, file) in [
        ("lock", root.join("Cargo.lock")),
        ("daemon", debug.join("rustysplashd")),
        ("worker", debug.join("rustysplash-document-worker")),
    ] {
        if file.canonicalize().map_err(|_| INVALID)? != file || input(inputs, key)? != hash_file(&file)? {
            return Err(INVALID);
        }
    }
    let host_monitor = (name == "host-1").then(|| input(inputs, "host_monitor")).transpose()?;
    let pattern_base_rss_bytes = if name == "schema-1" {
        let watchdog = debug.join("p2a-watchdog");
        if watchdog.canonicalize().map_err(|_| INVALID)? != watchdog
            || input(inputs, "watchdog")? != hash_file(&watchdog)?
        {
            return Err(INVALID);
        }
        match inputs.get("pattern_base_rss_bytes") {
            Some(bytes) => bytes.as_u64().ok_or(INVALID)?,
            None => 0,
        }
    } else {
        0
    };
    let tests = root.join("features/tests/p2a");
    let feature = root.join("features/p2a").join(format!("{name}.feature"));
    let module = name.strip_suffix("-1").ok_or(INVALID)?;
    Ok(json!({
        "run": run, "case": name.to_ascii_uppercase(),
        "pattern_base_rss_bytes": pattern_base_rss_bytes,
        "host_monitor": host_monitor,
        "identity": contract.get("identity").ok_or(INVALID)?,
        "binding_revision": inputs.get("binding_revision").ok_or(INVALID)?,
        "adoption": inputs.get("adoption").ok_or(INVALID)?,
        "source": input(inputs, "source")?, "build": input(inputs, "build")?,
        "runtime": input(inputs, "runtime")?, "configuration": input(inputs, "configuration")?,
        "observer": hash_file(&tests.join("observe.rs"))?,
        "assertion": hash_file(&tests.join(format!("{module}.rs")))?,
        "target": hash_file(&exe)?, "feature": hash_file(&feature)?,
        "fixtures": MANIFEST, "inputs": variable("SPLASH_P2A_BINDING_SHA256")?,
    }))
}

fn by_id<'a>(source: &'a Value, path: &str, id: &str) -> Result<&'a Value> {
    source.pointer(path).and_then(Value::as_array)
        .and_then(|list| list.iter().find(|item| item.get("id").and_then(Value::as_str) == Some(id)))
        .ok_or(INVALID)
}

impl Packet {
    pub fn open() -> Result<Self> {
        let run = variable("SPLASH_P2A_RUN_ID")?;
        let command = variable("SPLASH_P2A_COMMAND_ID")?;
        if run.is_empty() || run.len() > 96
            || !run.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(INVALID);
        }
        let (mode, name) = command.split_once('-').ok_or(INVALID)?;
        let case = CASES.iter().find(|c| c.id.to_ascii_lowercase() == name).ok_or(INVALID)?;
        let tag = format!("@{}", case.id);
        let mut args = env::args_os().skip(1);
        if args.next().as_deref() != Some(std::ffi::OsStr::new("--tags"))
            || args.next().as_deref() != Some(std::ffi::OsStr::new(&tag)) || args.next().is_some()
        {
            return Err(INVALID);
        }
        let parent = match mode {
            "scn" if env::var_os("SPLASH_P2A_CONTROL").is_none()
                && env::var_os("SPLASH_P2A_PARENT_SHA256").is_none() => None,
            "neg" if variable("SPLASH_P2A_CONTROL")? == case.id => {
                Some(variable("SPLASH_P2A_PARENT_SHA256")?)
            }
            _ => return Err(INVALID),
        };
        let root = workspace_root().join("docs/discovery/evidence").join(PHASE).join(&run);
        let dir = root.join(&command);
        if dir.canonicalize().map_err(|_| INVALID)? != dir || !dir.is_dir() {
            return Err(INVALID);
        }
        let bytes = read(&root.join(format!("{name}.json")), 16 << 10)?;
        if hex(&bytes) != variable("SPLASH_P2A_BINDING_SHA256")? {
            return Err(INVALID);
        }
        let inputs: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
        if inputs.get("run").and_then(Value::as_str) != Some(run.as_str())
            || inputs.get("case").and_then(Value::as_str) != Some(case.id)
        {
            return Err(INVALID);
        }
        let contract = contract(&inputs)?;
        let identity = binding(&run, name, &inputs, &contract)?;
        let entry = by_id(&contract, "/boundaryPacket/commands", &command)?;
        let argv = entry.get("argv").ok_or(INVALID)?.clone();
        if argv.as_array().and_then(|a| a.last()).and_then(Value::as_str) != Some(tag.as_str()) {
            return Err(INVALID);
        }
        let reasons = by_id(&contract, "/scenarioMatrix", case.id)?
            .pointer("/negativeControl/expectedRejection").and_then(Value::as_str)
            .ok_or(INVALID)?.split(" | ").map(str::to_owned).collect();
        // An interrupted command consumes the directory even without a receipt.
        if dir.join("receipt.json").try_exists().map_err(|_| INVALID)? {
            return Err(INVALID);
        }
        evidence::create(&dir.join("started.json"), &serde_json::to_vec(&identity).map_err(|_| INVALID)?)?;
        Ok(Self { case, command, dir, identity, argv, reasons, parent })
    }
}
