//! The authorized host attests the isolated build and mints two single-use
//! credentials. Neither the sibling checkout nor an ambient UAR is a fallback.
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use splash_features::fixtures::workspace_root;

use super::super::super::fixtures::{PHASE, hash_file, hex, read};
use super::{Fault, Result};

const INPUT: Fault = Fault::Blocked("isolated UAR installation unavailable");
const AUTH: Fault = Fault::Blocked("missing private UAR credentials");
const UAR: &str = "06c7a0e5083039d43e079e8719ebb05f1b8952ee";
const LITER: &str = "0c0376ba4c2be77703fb295dd5ca42f95b5e4c20";
const POLICIES: [&str; 3] = ["default.cedar", "tool-approval.cedar", "skill-mutation.cedar"];

pub(super) struct Installation {
    root: PathBuf,
    pub binary: PathBuf,
    weather: PathBuf,
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value.get(key).and_then(Value::as_str).ok_or(INPUT)
}

fn directory(path: &Path) -> Result<()> {
    if path.canonicalize().map_err(|_| INPUT)? != path || !path.is_dir() {
        return Err(INPUT);
    }
    Ok(())
}

fn runtime_manifest(root: &Path) -> Result<Value> {
    // Recheck the exact binding already admitted by Packet::open.
    let run = env::var("SPLASH_P2A_RUN_ID").map_err(|_| INPUT)?;
    let path = workspace_root().join("docs/discovery/evidence").join(PHASE)
        .join(run).join("agent-1.json");
    let bytes = read(&path, 16 << 10)?;
    if hex(&bytes) != env::var("SPLASH_P2A_BINDING_SHA256").map_err(|_| INPUT)? {
        return Err(INPUT);
    }
    let binding: Value = serde_json::from_slice(&bytes).map_err(|_| INPUT)?;
    let manifest = read(&root.join("runtime.json"), 64 << 10)?;
    if hex(&manifest) != text(&binding, "runtime")? {
        return Err(INPUT);
    }
    serde_json::from_slice(&manifest).map_err(|_| INPUT)
}

impl Installation {
    pub fn open() -> Result<Self> {
        let root = PathBuf::from(env::var_os("SPLASH_P2A_UAR_ROOT").ok_or(INPUT)?);
        directory(&root)?;
        let temp = env::temp_dir().canonicalize().map_err(|_| INPUT)?;
        if !root.starts_with(&temp) || root == temp
            || root.metadata().map_err(|_| INPUT)?.permissions().mode() & 0o777 != 0o700
        {
            return Err(INPUT);
        }
        let manifest = runtime_manifest(&root)?;
        let binary = root.join("universal-agent-runtime");
        let weather = PathBuf::from(env!("CARGO_BIN_EXE_p2a-weather"))
            .canonicalize().map_err(|_| INPUT)?;
        if text(&manifest, "uar")? != UAR || text(&manifest, "liter")? != LITER
            || binary.canonicalize().map_err(|_| INPUT)? != binary
            || hash_file(&binary)? != text(&manifest, "uar_sha256")?
            || hash_file(&weather)? != text(&manifest, "weather_sha256")?
        {
            return Err(INPUT);
        }
        directory(&root.join("uar/vendor/git/liter-llm"))?;
        directory(&root.join("uar/src/uar/runtime/matching/models"))?;
        let policies = manifest.get("policies").ok_or(INPUT)?;
        for name in POLICIES {
            let bytes = read(&root.join("uar/policies").join(name), 1 << 20)?;
            if hex(&bytes) != text(policies, name)? {
                return Err(INPUT);
            }
        }
        Ok(Self { root, binary, weather })
    }

    pub fn credentials(&self, index: usize) -> Result<Credentials> {
        let path = self.root.join(format!("credentials-{index}.json"));
        if path.metadata().map_err(|_| AUTH)?.permissions().mode() & 0o777 != 0o600 {
            return Err(AUTH);
        }
        let bytes = read(&path, 16 << 10)?;
        let data: Value = serde_json::from_slice(&bytes).map_err(|_| AUTH)?;
        let key = |name| {
            let value = text(&data, name)?;
            if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(AUTH);
            }
            Ok(value.to_owned())
        };
        let secret = key("jwt_secret")?;
        let admin = key("admin_key")?;
        let token = text(&data, "bearer")?.to_owned();
        if secret == admin || token.split('.').count() != 3 || !token.is_ascii() {
            return Err(AUTH);
        }
        Ok(Credentials { secret, admin, token })
    }

    pub fn configure(
        &self, work: &Path, index: usize, url: &str, model: &str,
    ) -> Result<Credentials> {
        let job = work.parent().ok_or(INPUT)?;
        directory(job)?;
        let auth = self.credentials(index)?;
        for name in ["home", "tmp", "empty", "ingest", "policies"] {
            fs::DirBuilder::new().mode(0o700).create(work.join(name)).map_err(|_| INPUT)?;
        }
        for name in POLICIES {
            fs::copy(self.root.join("uar/policies").join(name), work.join("policies").join(name))
                .map_err(|_| INPUT)?;
        }
        let models = self.root.join("uar/src/uar/runtime/matching/models");
        let config = json!({
            "server": {
                "host":"127.0.0.1", "port":0, "grpc_port":0, "shutdown_timeout_secs":10,
                "ingest_directory":work.join("ingest"), "mcp_shared_transports_enabled":true
            },
            "security": {
                "jwt_required":true, "jwt_secret":auth.secret,
                "settings_mutation_auth_required":true, "settings_admin_key":auth.admin
            },
            "persistence":{"provider":"memory", "external_cache_enabled":false},
            "models":{"models_dir":models},
            "skill_source_roots":[], "skill_evolution":{"enabled":false},
            "native_tools":{
                "file_tools_enabled":false, "web_fetch_enabled":false,
                "terminal_exec_enabled":false, "session_search_enabled":false
            },
            "memory":{"enabled":false, "mcp_http_enabled":false},
            "resilience":{"retries_enabled":false, "retry_max_attempts":1},
            "failover":{"enabled":false},
            "llm":{
                "model":format!("rustysplash/{model}"), "base_url":url, "protocol":"chat",
                "tracing":false, "max_retries":0, "embedding":{"models_dir":models}
            },
            "providers":[{
                "id":"rustysplash", "enabled":true, "base_url":url, "protocol":"chat",
                "default_model":model, "models":[{"id":model, "supports_tools":true}]
            }]
        });
        let catalog = json!({"mcpServers":{"weather":{
            "command":self.weather, "args":[index.to_string(),job.join("weather.ledger")],
            "preapproved_tools":["lookup_place","lookup_weather"]
        }}});
        for (name, data) in [("config.yaml", config), ("mcp.json", catalog)] {
            let bytes = serde_json::to_vec(&data).map_err(|_| INPUT)?;
            fs::OpenOptions::new().write(true).create_new(true).mode(0o600)
                .open(work.join(name)).and_then(|mut file| file.write_all(&bytes))
                .map_err(|_| INPUT)?;
        }
        Ok(auth)
    }
}

pub(super) struct Credentials {
    pub secret: String,
    pub admin: String,
    pub token: String,
}
