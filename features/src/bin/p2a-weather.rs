//! AGENT-1's local MCP server. Each stdio connection starts without a place.
//! Only tool outcomes and the before/after state codes reach the audit file.
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

const TABLE: &[u8] = include_bytes!(
    "../../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/agent.json"
);

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

#[derive(Default)]
enum State<'a> {
    #[default]
    Empty,
    Issued(&'a str),
    Delivered,
}

impl State<'_> {
    fn code(&self) -> u8 {
        match self {
            Self::Empty => b'0',
            Self::Issued(_) => b'1',
            Self::Delivered => b'2',
        }
    }
}

struct Session<'a> {
    job: &'a Value,
    state: State<'a>,
    ledger: File,
}

impl Session<'_> {
    fn call(&mut self, request: &Value) -> io::Result<Value> {
        let before = self.state.code();
        let name = request.pointer("/params/name").and_then(Value::as_str);
        let args = request.pointer("/params/arguments");
        let (event, text) = match (&self.state, name, args) {
            (State::Empty, Some("lookup_place"), Some(input))
                if self.job.get("placeInput") == Some(input) =>
            {
                let place = self.job.get("placeOutput").ok_or_else(invalid)?;
                let id = place.get("id").and_then(Value::as_str).ok_or_else(invalid)?;
                self.state = State::Issued(id);
                (b'P', place.to_string())
            }
            (State::Issued(id), Some("lookup_weather"), Some(input))
                if self.job.get("weatherInput") == Some(input)
                    && input.get("id").and_then(Value::as_str) == Some(*id) =>
            {
                let weather = self.job.get("weatherOutput").ok_or_else(invalid)?;
                self.state = State::Delivered;
                (b'W', weather.to_string())
            }
            _ => (b'R', "refused".to_owned()),
        };
        self.ledger.write_all(&[before, event, self.state.code()])?;
        Ok(json!({"content": [{"type": "text", "text": text}], "isError": event == b'R'}))
    }
}

fn serve() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let slot = match args.next().as_deref().and_then(|s| s.to_str()) {
        Some("0") => 0_usize,
        Some("1") => 1,
        _ => return Err(invalid()),
    };
    let path = PathBuf::from(args.next().ok_or_else(invalid)?);
    if !path.is_absolute() || args.next().is_some() {
        return Err(invalid());
    }
    let fixture: Value = serde_json::from_slice(TABLE)?;
    let mut session = Session {
        job: fixture.get("jobs").and_then(|jobs| jobs.get(slot)).ok_or_else(invalid)?,
        state: State::Empty,
        // Catalog discovery may open another connection. Never erase prior calls.
        ledger: OpenOptions::new().append(true).create(true).mode(0o600).open(path)?,
    };
    let catalog = json!({"tools": [
        {
            "name": "lookup_place",
            "description": "Find the district and local weather ID for a place.",
            "inputSchema": fixture.pointer("/tools/0/input").ok_or_else(invalid)?
        },
        {
            "name": "lookup_weather",
            "description": "Find the Celsius temperature using the ID returned by lookup_place.",
            "inputSchema": fixture.pointer("/tools/1/input").ok_or_else(invalid)?
        }
    ]});
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        if input.by_ref().take(64 * 1024).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        if line.last() != Some(&b'\n') {
            return Err(invalid());
        }
        let request: Value = serde_json::from_slice(&line)?;
        let Some(id) = request.get("id") else {
            continue; // Notifications have no JSON-RPC reply.
        };
        let method = request.get("method").and_then(Value::as_str);
        let result = match method {
            Some("initialize") => Some(json!({
                "protocolVersion": request.pointer("/params/protocolVersion").ok_or_else(invalid)?,
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "weather", "version": "1.0.0"}
            })),
            Some("ping") => Some(json!({})),
            Some("tools/list") => Some(catalog.clone()),
            Some("tools/call") => Some(session.call(&request)?),
            _ => None,
        };
        let response = match result {
            Some(value) => json!({"jsonrpc": "2.0", "id": id, "result": value}),
            None => json!({"jsonrpc": "2.0", "id": id,
                "error": {"code": -32601, "message": "method not found"}}),
        };
        serde_json::to_writer(&mut output, &response)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
}

fn main() -> ExitCode {
    if serve().is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
