//! Resolve each isolated configuration through the built daemon. --print-config
//! shares startup validation and exits before the listener or engine is created.
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use splash_features::fixtures::model_dir;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::{Checks, Context, Fault, MISSING, Result, live};

const KEYS: [&str; 2] = ["pattern_match_timeout_us", "pattern_cpu_budget_us"];
const IO: Fault = Fault::Blocked("pattern configuration unavailable");

#[derive(Default)]
struct Layers {
    yaml: Vec<(String, String)>,
    env: Vec<(String, String)>,
    cli: Vec<(String, String)>,
}

impl Layers {
    fn add(&mut self, index: usize, key: &str, value: &str) -> Result<()> {
        let pair = (key.to_owned(), value.to_owned());
        match index {
            1 => self.yaml.push(pair),
            2 => self.env.push(pair),
            3 => self.cli.push(pair),
            _ => return Err(MISSING),
        }
        Ok(())
    }

    async fn read(&self, scratch: &Path, row: usize) -> Result<Value> {
        let exe = std::env::current_exe().map_err(|_| IO)?;
        let daemon = exe.parent().and_then(Path::parent).ok_or(IO)?.join("rustysplashd");
        let mut command = Command::new(daemon);
        command.env_clear().arg("--print-config").arg("--home").arg(scratch)
            .arg("--engine-model").arg(model_dir()).kill_on_drop(true)
            .stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
        if !self.yaml.is_empty() {
            let path = scratch.join(format!("profile-{row}.yaml"));
            let text: String = self.yaml.iter().map(|(k, v)| format!("{k}: {v}\n")).collect();
            command.arg("--config").arg(&path);
            spawn_blocking(move || std::fs::write(path, text)).await
                .map_err(|_| IO)?.map_err(|_| IO)?;
        }
        for (key, val) in &self.env {
            command.env(format!("RUSTYSPLASH_{}", key.to_ascii_uppercase()), val);
        }
        for (key, val) in &self.cli {
            command.arg(format!("--{}={val}", key.replace('_', "-")));
        }
        let mut child = command.spawn().map_err(|_| IO)?;
        let mut bytes = Vec::new();
        // The pipe is single-use. On interruption discard it, kill and reap.
        let read = timeout(Duration::from_secs(15), async {
            child.stdout.take().ok_or(IO)?.take(65_537).read_to_end(&mut bytes)
                .await.map_err(|_| IO)?;
            child.wait().await.map_err(|_| IO)
        }).await;
        let Ok(Ok(status)) = read else {
            let _ = child.start_kill();
            child.wait().await.map_err(|_| Fault::Fail("configuration child unreaped"))?;
            return Err(IO);
        };
        let pair = if status.success() {
            let value: Value = serde_json::from_slice(&bytes).map_err(|_| IO)?;
            Some(KEYS.map(|key| value.get(key).and_then(Value::as_u64)))
        } else {
            None
        };
        Ok(json!({"exit":status.code(), "pair":pair, "empty":bytes.is_empty()}))
    }
}

pub(super) async fn collect(ctx: &Context, profiles: &Value) -> Result<Vec<Value>> {
    let mut records = Vec::new();
    for sequence in ["/preflight/layers", "/preflight/increasingLayers"] {
        let mut layers = Layers::default();
        for (step, row) in profiles.pointer(sequence).and_then(Value::as_array)
            .ok_or(MISSING)?.iter().enumerate()
        {
            if step > 0 {
                let pair: [u64; 2] = serde_json::from_value(row.get("set").ok_or(MISSING)?.clone())
                    .map_err(|_| MISSING)?;
                for (key, value) in KEYS.into_iter().zip(pair) {
                    layers.add(step, key, &value.to_string())?;
                }
            }
            records.push(layers.read(&ctx.scratch, records.len()).await?);
        }
    }
    for (key, above) in KEYS.into_iter().zip(["50001", "10000001"]) {
        for step in 1..=3 {
            for value in ["0", "-1", "1.5", "18446744073709551616", above] {
                let mut layers = Layers::default();
                layers.add(step, key, value)?;
                records.push(layers.read(&ctx.scratch, records.len()).await?);
            }
        }
    }
    Ok(records)
}

pub(super) async fn overrides(service: &live::Live<'_>, base: &Value) -> Result<Vec<Value>> {
    let mut results = Vec::new();
    for key in KEYS {
        let mut request = base.clone();
        request.as_object_mut().ok_or(MISSING)?.insert(key.into(), json!(1));
        let wire = service.chat(&request).await?;
        let body = wire.json()?;
        let snapshot = service.observer.snapshot()?;
        let id = wire.request_id(&snapshot)?;
        let invocation = snapshot.request(&id)?;
        results.push(json!({
            "status":wire.status,
            "unsupported":body.pointer("/error/code").and_then(Value::as_str) == Some("unsupported_field"),
            "dispatches":snapshot.dispatches(),
            "validations":invocation.validations.len(),
            "submitted":!invocation.core.is_empty(),
        }));
    }
    Ok(results)
}

pub(super) fn compare(rows: &[Value], clients: &[Value], checks: &mut Checks) -> Result<()> {
    checks.witness(rows.len() == 38, "missing configuration cases")?;
    let default = [50_000, 10_000_000];
    let low = [20_000, 4_000_000];
    let mid = [30_000, 6_000_000];
    let high = [40_000, 8_000_000];
    for (row, pair) in rows.iter().zip([default, high, mid, low, default, low, mid, high]) {
        checks.require(row.get("exit") == Some(&json!(0)) && row.get("pair") == Some(&json!(pair)),
            "operator pattern precedence")?;
    }
    checks.require(rows.iter().skip(8).all(|row| row.get("exit") == Some(&json!(2))
        && row.get("empty") == Some(&Value::Bool(true))), "invalid pattern setting accepted")?;
    checks.witness(clients.len() == 2, "missing client override observations")?;
    checks.require(clients.iter().all(|row| *row == json!({
        "status":400, "unsupported":true, "dispatches":0, "validations":0, "submitted":false,
    })), "client pattern override")?;
    Ok(())
}
