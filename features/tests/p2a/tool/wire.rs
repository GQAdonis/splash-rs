//! Independent Chat Completions client. Keep the response and arguments
//! private. Only the frozen alternating input goes to the Attach decoder.
use std::io::Read;

use serde_json::{Value, json};
use splash_core::{DecodedFinish, decode_attach_output};

use super::super::live::{Live, Wire};
use super::{Context, Fault, INVALID, REFERENCE, Result, array, string};

pub(super) struct Call {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Default)]
pub(super) struct Turn {
    pub calls: Vec<Call>,
    pub finish: Option<String>,
    pub fragments: Vec<(usize, usize, usize)>,
    pub split: Option<Split>,
}

#[derive(Clone, Copy)]
pub(super) struct Split {
    pub event: usize,
    pub slot: usize,
    pub reads: [usize; 2],
}

impl Turn {
    fn append(&mut self, message: &Value, event: Option<usize>) -> Result<()> {
        let Some(calls) = message.get("tool_calls") else { return Ok(()) };
        for (position, entry) in calls.as_array().ok_or(INVALID)?.iter().enumerate() {
            let index = match event {
                Some(_) => index(entry)?,
                None => position,
            };
            if let Some(id) = entry.get("id") {
                let id = id.as_str().ok_or(INVALID)?;
                if index != self.calls.len() || id.is_empty()
                    || self.calls.iter().any(|call| call.id == id)
                    || string(entry, "/type")? != "function"
                {
                    return Err(Fault::Fail("invalid live tool identity"));
                }
                self.calls.push(Call {
                    id: id.to_owned(),
                    name: string(entry, "/function/name")?.to_owned(),
                    arguments: String::new(),
                });
            } else if event.is_none() || entry.pointer("/function/name").is_some()
                || entry.get("type").is_some()
            {
                return Err(INVALID);
            }
            let call = self.calls.get_mut(index).ok_or(INVALID)?;
            if let Some(value) = entry.pointer("/function/arguments") {
                let fragment = value.as_str().ok_or(INVALID)?;
                call.arguments.push_str(fragment);
                if let Some(seq) = event {
                    self.fragments.push((seq, index, fragment.len()));
                }
            } else if event.is_none() || entry.get("id").is_none() {
                return Err(INVALID);
            }
        }
        Ok(())
    }

    fn choice(&mut self, frame: &Value, event: Option<usize>) -> Result<()> {
        let choices = array(frame, "/choices")?;
        if choices.is_empty() && event.is_some() && self.finish.is_some()
            && frame.get("usage").is_some_and(Value::is_object)
        {
            return Ok(());
        }
        let [choice] = choices else { return Err(INVALID) };
        if self.finish.is_some() || choice.get("index").and_then(Value::as_u64) != Some(0) {
            return Err(INVALID);
        }
        let field = if event.is_some() { "delta" } else { "message" };
        self.append(choice.get(field).filter(|v| v.is_object()).ok_or(INVALID)?, event)?;
        if let Some(reason) = choice.get("finish_reason").filter(|v| !v.is_null()) {
            self.finish = Some(reason.as_str().ok_or(INVALID)?.to_owned());
        }
        Ok(())
    }
}

fn index(entry: &Value) -> Result<usize> {
    entry.get("index").and_then(Value::as_u64)
        .and_then(|i| usize::try_from(i).ok()).ok_or(INVALID)
}

// Read each available HTTP body block through a one-byte client buffer,
// before asking for more. This witnesses the consumer boundary even when
// the transport coalesces both bytes. Never reserialize a parsed argument.
#[derive(Default)]
struct Reader {
    line: Vec<u8>,
    position: usize,
    event: usize,
    lead: Option<usize>,
    pair: Option<[usize; 2]>,
    split: Option<Split>,
}

// The pinned publisher emits compact JSON. Only accept literal bytes
// inside its arguments string, accounting for escaped inner quotes.
fn in_argument(line: &[u8], offset: usize) -> bool {
    let Some(prefix) = line.get(..offset) else { return false };
    let key = br#""arguments":""#;
    let Some(start) = prefix.windows(key.len()).position(|w| w == key) else { return false };
    let Some(value) = prefix.get(start + key.len()..) else { return false };
    let mut bytes = value.iter();
    while let Some(&byte) = bytes.next() {
        if byte == b'"' || (byte == b'\\' && bytes.next().is_none()) {
            return false;
        }
    }
    true
}

impl Reader {
    fn read(&mut self, mut input: &[u8], turn: &mut Turn) -> Result<()> {
        while !input.is_empty() {
            let mut byte = [0];
            input.read_exact(&mut byte).map_err(|_| INVALID)?;
            self.position += 1;
            if let Some(first) = self.lead.take() && byte == [0xa9] {
                self.pair = Some([first, self.position]);
            }
            if byte == [0xc3] {
                self.lead = Some(self.position);
            }
            if byte != [b'\n'] {
                self.line.extend_from_slice(&byte);
                continue;
            }
            let line = self.line.strip_suffix(b"\r").unwrap_or(&self.line);
            if let Some(data) = line.strip_prefix(b"data:") {
                let payload = data.strip_prefix(b" ").unwrap_or(data);
                if payload != b"[DONE]" {
                    let frame: Value = serde_json::from_slice(payload).map_err(|_| INVALID)?;
                    if let Some(calls) = frame.pointer("/choices/0/delta/tool_calls") {
                        // The pinned publisher sends one delta per event.
                        let [entry] = calls.as_array().ok_or(INVALID)?.as_slice() else {
                            return Err(INVALID);
                        };
                        if let Some(argument) = entry.pointer("/function/arguments")
                            .and_then(Value::as_str)
                            && argument.contains('é')
                            && let Some(reads) = self.pair
                            && let Some(offset) = reads.first().and_then(|read| {
                                read.checked_sub(self.position - self.line.len())
                            })
                            && in_argument(line, offset)
                        {
                            let record = Split { event: self.event, slot: index(entry)?, reads };
                            if self.split.replace(record).is_some() {
                                return Err(Fault::Fail("ambiguous live split"));
                            }
                        }
                    }
                    turn.choice(&frame, Some(self.event))?;
                }
                self.event += 1;
            }
            self.pair = None;
            self.line.clear();
        }
        Ok(())
    }
}

pub(super) async fn receive(
    live: &Live<'_>, body: &Value, streamed: bool, pair: bool,
) -> Result<(Wire, Turn)> {
    let mut turn = Turn::default();
    if !streamed {
        let wire = live.chat(body).await?;
        if wire.status == 200 {
            turn.choice(&wire.success_json()?, None)?;
        }
        return Ok((wire, turn));
    }

    let mut stream = live.open(body).await?;
    if stream.wire.status != 200 {
        return Ok((stream.finish().await?, turn));
    }
    let mut reader = Reader::default();
    while stream.read().await? {
        if pair {
            let block = stream.wire.body.get(reader.position..).ok_or(INVALID)?;
            reader.read(block, &mut turn)?;
        }
    }
    let wire = stream.wire;
    let events = wire.events()?;
    if events.last().is_none_or(|e| e.data.is_some()) {
        return Err(INVALID);
    }
    for (seq, event) in events.iter().enumerate() {
        if let Some(frame) = &event.data {
            if !pair {
                turn.choice(frame, Some(seq))?;
            }
        } else if seq + 1 != events.len() {
            return Err(INVALID);
        }
    }
    if pair {
        if reader.event != events.len() || !reader.line.is_empty() {
            return Err(INVALID);
        }
        if let Some(split) = reader.split {
            let [first, second] = split.reads;
            let frame = events.get(split.event).and_then(|e| e.data.as_ref()).ok_or(INVALID)?;
            let item = frame.pointer("/choices/0/delta/tool_calls/0").ok_or(INVALID)?;
            if index(item)? != split.slot || !string(item, "/function/arguments")?.contains('é')
                || wire.body.get(first - 1..second) != Some("é".as_bytes())
            {
                return Err(Fault::Fail("unlinked byte observation"));
            }
            turn.split = Some(split);
        }
    }
    Ok((wire, turn))
}

pub(super) async fn compatibility(ctx: &Context) -> Result<Value> {
    let bytes = ctx.fixtures.bytes("tool-interleaved.sse")?.to_vec();
    let expected = ctx.fixtures.json("tool-expected.json")?;
    tokio::task::spawn_blocking(move || {
        let output = decode_attach_output(bytes.chunks(1))
            .map_err(|_| Fault::Fail("Attach rejected alternating calls"))?;
        let mut indexes = Vec::new();
        let mut markers = 0;
        for line in bytes.split(|byte| *byte == b'\n').filter(|line| !line.is_empty()) {
            let data = line.strip_prefix(b"data: ").ok_or(REFERENCE)?;
            if data == b"[DONE]" {
                markers += 1;
                continue;
            }
            let frame: Value = serde_json::from_slice(data).map_err(|_| REFERENCE)?;
            if frame.get("id") != expected.get("streamId") {
                return Err(REFERENCE);
            }
            if let Some(calls) = frame.pointer("/choices/0/delta/tool_calls") {
                for entry in calls.as_array().ok_or(REFERENCE)? {
                    indexes.push(index(entry)?);
                }
            }
        }
        let calls = array(&expected, "/indexedCalls")?;
        let bindings = calls.len() == output.tool_calls.len()
            && calls.iter().zip(&output.tool_calls).all(|(item, call)| {
                index(item) == Ok(call.index)
                    && string(item, "/id") == Ok(call.id.as_str())
                    && string(item, "/name") == Ok(call.name.as_str())
                    && item.get("arguments").and_then(Value::as_object) == Some(&call.arguments)
            });
        Ok(json!({
            "indexes": indexes, "expected": expected.get("fragmentIndexes"),
            "bindings": bindings, "count": output.tool_calls.len(),
            "done": expected.get("doneCount") == Some(&json!(markers)),
            "finish": output.finish == DecodedFinish::ToolCalls
                && string(&expected, "/finish")? == "tool_calls"
        }))
    }).await.map_err(|_| Fault::Blocked("Attach decoder worker unavailable"))?
}
