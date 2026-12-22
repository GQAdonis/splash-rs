//! Observe both sides of each v20 mask exchange. The pending anchor has
//! not yet committed. Only preceding Tokens frames move the persistent row.
use std::time::Duration;

use serde_json::{Value, json};
use splash_core::{FrameType, Observation};

use super::super::super::observe::Frame;
use super::{
    Checks, FIXTURE, Fault, INVALID, Live, MISSING, Request, Result, TokenTable, body_for, calls,
    number, replace, submit, text,
};

// schema.json and the pinned ExecutionGeometry.h, Model.hpp, Bootstrap.mm:
// Ready.maskRows = targetVerifyRows + 1. Compare with every worker limit.
const WIDTH: usize = 7760;
const CAP: usize = 16;
const BAD: Fault = Fault::Fail("invalid native mask exchange");
const CHILD: &str = "wrong child mask";
const SIBLING: &str = "wrong sibling mask";
const DIGITS: [u32; 3] = [196608, 98304, 393216];

pub(super) async fn collect(
    live: &Live<'_>, base: &Value, branch: &Value, table: &TokenTable,
) -> Result<Value> {
    let mut body = body_for(base, branch)?;
    replace(&mut body, "/messages/0/content", branch.get("prompt").ok_or(FIXTURE)?.clone())?;
    let initial = initial_mask(branch, table).await?;
    let (status, response, request) = submit(live, &body).await?;
    if status != 200 || text(&response, "/choices/0/finish_reason")? != "stop" {
        return Err(INVALID);
    }
    let tokens = request.committed()?;
    let answer = text(&response, "/choices/0/message/content")?;
    if table.visible(&tokens)? != answer.as_bytes()
        || !matches!(answer, "\"10x\"" | "\"11x\"" | "\"22x\"" | "\"23x\"")
    {
        return Err(INVALID);
    }
    let mut fork = Fork { initial, sample: None };
    let tree = exchanges(&request, &tokens, |batch| fork.observe(batch, table))?;

    let name = branch.get("forcedName").and_then(Value::as_str).ok_or(FIXTURE)?;
    let tool = json!({
        "tool":{"type":"function","function":{
            "name":name,"strict":true,
            "parameters":{"type":"object","properties":{},"additionalProperties":false},
        }},
        "tool_choice":{"type":"function","function":{"name":name}},
    });
    let (status, response, request) = submit(live, &body_for(base, &tool)?).await?;
    let [call] = calls(response.pointer("/choices/0/message").ok_or(INVALID)?)? else {
        return Err(INVALID);
    };
    if status != 200 || text(&response, "/choices/0/finish_reason")? != "tool_calls"
        || text(call, "/function/name")? != name
        || serde_json::from_str::<Value>(text(call, "/function/arguments")?).ok() != Some(json!({}))
    {
        return Err(INVALID);
    }
    let tokens = request.committed()?;
    let mut opening = Opening::new(name, &tokens, table)?;
    let forced = exchanges(&request, &tokens, |batch| opening.observe(batch, &tokens))?;
    Ok(json!({
        "tree":tree, "fork":fork.sample, "forced":forced,
        "opening":opening.length, "covered":opening.covered, "caps":opening.caps,
        "resumed":opening.resumed,
    }))
}

// No leading whitespace without reasoning (server/tool_schema.py:248-259).
// Enumerate every ordinary token whose full byte string starts a legal value.
async fn initial_mask(branch: &Value, table: &TokenTable) -> Result<Vec<u32>> {
    if number(branch, "/vocabulary")? != (32 * WIDTH) as u64
        || number(branch, "/words")? != WIDTH as u64
        || text(branch, "/selectedChild")? != "\"1"
        || table.raw(&[15, 16, 17, 18])?.as_slice() != b"0123"
    {
        return Err(FIXTURE);
    }
    for (index, word) in DIGITS.into_iter().enumerate() {
        if number(branch, &format!("/rows/{index}/firstWord"))? != u64::from(word) {
            return Err(FIXTURE);
        }
    }
    let mut initial = vec![0u32; WIDTH];
    for (index, (id, bytes)) in table.entries().enumerate() {
        if index % 1024 == 0 {
            tokio::task::yield_now().await;
        }
        if !bytes.is_empty() && [b"\"10x\"", b"\"11x\"", b"\"22x\"", b"\"23x\""]
            .iter().any(|answer| answer.starts_with(bytes))
        {
            *initial.get_mut(id as usize / 32).ok_or(FIXTURE)? |= 1 << (id % 32);
        }
    }
    Ok(initial)
}

struct Row<'a> {
    words: &'a [u32],
    forced: Vec<u32>,
    path: Vec<u32>,
    parent: Option<usize>,
    rejected: bool,
}

impl Row<'_> {
    fn allows(&self, token: u32) -> bool {
        self.words.get(token as usize / 32).is_some_and(|word| word & (1 << (token % 32)) != 0)
    }
}

struct Batch<'a> {
    id: u64,
    commits: &'a [u32],
    rows: Vec<Row<'a>>,
}

fn word<const N: usize>(bytes: &mut &[u8]) -> Result<[u8; N]> {
    let (field, rest) = bytes.split_first_chunk::<N>().ok_or(BAD)?;
    *bytes = rest;
    Ok(*field)
}

fn header<'a>(frame: &'a Frame, bytes: &mut &'a [u8]) -> Result<(u64, usize, usize)> {
    *bytes = frame.payload()?.get(8..).ok_or(BAD)?;
    Ok((
        u64::from_le_bytes(word(bytes)?),
        u32::from_le_bytes(word(bytes)?) as usize,
        u32::from_le_bytes(word(bytes)?) as usize,
    ))
}

fn exchanges(
    request: &Request, tokens: &[u32], mut inspect: impl FnMut(&Batch<'_>) -> Result<()>,
) -> Result<Value> {
    let engine = request.engine_id()?;
    let mut replies = request.frames.iter().filter(|frame| frame.kind == FrameType::MaskResponse);
    let mut runs = request.core.iter().filter_map(|(_, event)| match event {
        Observation::ForcedRun { row, available, limit, capped } =>
            Some((*row, *available, *limit, *capped)),
        _ => None,
    });
    let mut committed = 0usize;
    let mut previous = 0;
    let mut slowest = Duration::ZERO;
    let mut rejected = 0usize;
    let mut maximum = 0usize;
    let mut batches = 0usize;
    for frame in &request.frames {
        if frame.kind == FrameType::Tokens {
            let mut payload = frame.payload()?.get(12..).ok_or(BAD)?;
            committed += u32::from_le_bytes(word(&mut payload)?) as usize;
            continue;
        }
        if frame.kind != FrameType::MaskRequest {
            continue;
        }
        let reply = replies.next().ok_or(BAD)?;
        let elapsed = reply.at.checked_duration_since(frame.at).ok_or(BAD)?;
        slowest = slowest.max(elapsed);
        let mut proposals = &[][..];
        let mut payload = &[][..];
        let (id, width, count) = header(frame, &mut proposals)?;
        let (reply_id, size, pairs) = header(reply, &mut payload)?;
        if id <= previous || id != reply_id || width != WIDTH || count > CAP
            || size != WIDTH * (count + 1) || pairs % 2 != 0 || pairs > (count + 1) * CAP * 2
            || payload.len() != 4 * (size + pairs) || proposals.len() != 8 * count
            || (previous == 0 && (count != 0 || committed != 0))
        {
            return Err(BAD);
        }
        previous = id;
        batches += 1;
        let commits = tokens.get(..committed).ok_or(BAD)?;
        let (bits, mut forced) = payload.split_at_checked(size * 4).ok_or(BAD)?;
        let words: Vec<u32> = bits.as_chunks::<4>().0.iter().copied().map(u32::from_le_bytes).collect();
        let mut rows: Vec<Row<'_>> = words.chunks_exact(WIDTH).map(|words| Row {
            words, forced: Vec::new(), path: Vec::new(), parent: None, rejected: false,
        }).collect();
        let mut last = 0;
        while !forced.is_empty() {
            let index = u32::from_le_bytes(word(&mut forced)?) as usize;
            let token = u32::from_le_bytes(word(&mut forced)?);
            if index < last || (count > 0 && index == 0) || token as usize >= WIDTH * 32 {
                return Err(BAD);
            }
            rows.get_mut(index).ok_or(BAD)?.forced.push(token);
            last = index;
        }
        let (mut simulated, mut parents) = proposals.split_at_checked(4 * count).ok_or(BAD)?;
        for (index, row) in rows.iter().enumerate() {
            let (ordinal, available, limit, capped) = runs.next().ok_or(MISSING)?;
            if index != ordinal || limit != CAP || available.min(CAP) != capped
                || capped != row.forced.len() || row.words.iter().all(|&word| word == 0)
                || row.forced.first().is_some_and(|&token| !row.allows(token))
            {
                return Err(BAD);
            }
            maximum = maximum.max(capped);
        }
        for position in 0..count {
            let token = u32::from_le_bytes(word(&mut simulated)?);
            let parent = match (position, u32::from_le_bytes(word(&mut parents)?)) {
                (0, u32::MAX) => 0,
                (_, p) if (p as usize) < position => p as usize + 1,
                _ => return Err(BAD),
            };
            let (before, after) = rows.split_at_mut_checked(position + 1).ok_or(BAD)?;
            let prior = before.get(parent).ok_or(BAD)?;
            let row = after.first_mut().ok_or(BAD)?;
            row.parent = Some(parent);
            row.path.clone_from(&prior.path);
            row.path.push(token);
            row.rejected = prior.rejected || !prior.allows(token) || matches!(token, 248044 | 248046);
            if position == 0 && !prior.allows(token) {
                return Err(Fault::Fail("mask omitted pending anchor"));
            }
            if row.rejected {
                rejected += 1;
                if row.words != prior.words || !row.forced.is_empty() {
                    return Err(Fault::Fail("rejected proposal changed its parent mask"));
                }
            }
        }
        inspect(&Batch { id, commits, rows })?;
    }
    if replies.next().is_some() || runs.next().is_some() || batches == 0 || committed != tokens.len() {
        return Err(BAD);
    }
    Ok(json!({
        "engine":engine, "batches":batches, "last":previous, "rejected":rejected,
        "maximum":maximum, "slowest_ns":slowest.as_nanos() as u64,
    }))
}

struct Fork {
    initial: Vec<u32>,
    sample: Option<Value>,
}

impl Fork {
    fn observe(&mut self, batch: &Batch<'_>, table: &TokenTable) -> Result<()> {
        let base = table.raw(batch.commits)?;
        for (index, row) in batch.rows.iter().enumerate() {
            if row.rejected {
                continue;
            }
            let mut prefix = base.clone();
            prefix.extend(table.raw(&row.path)?);
            let ordinal = match prefix.as_slice() {
                b"" => {
                    if row.words != self.initial.as_slice() {
                        return Err(Fault::Fail("incorrect initial grammar mask"));
                    }
                    continue;
                }
                b"\"" => 0,
                b"\"1" => 1,
                b"\"2" => 2,
                _ => continue,
            };
            // A first word identifies a full row only once every other
            // word is proven zero. Keep no model tokens in the receipt.
            let (&first, rest) = row.words.split_first().ok_or(BAD)?;
            if Some(&first) != DIGITS.get(ordinal) || rest.iter().any(|&word| word != 0) {
                return Err(Fault::Fail("incorrect digit allowlist"));
            }
            if ordinal != 0 || self.sample.is_some() {
                continue;
            }
            let child = |digit| batch.rows.iter().enumerate().find(|(_, item)| {
                item.parent == Some(index) && item.path.last() == Some(&digit) && !item.rejected
            });
            if let (Some((left, one)), Some((right, two))) = (child(16), child(17)) {
                self.sample = Some(json!({
                    "frame":batch.id, "rows":[index,left,right], "expected":DIGITS,
                    "observed":[first,one.words.first().ok_or(BAD)?,two.words.first().ok_or(BAD)?],
                }));
            }
        }
        Ok(())
    }
}

// Verify the long deterministic opening against the literal fixture. Its
// digits are individual vocabulary entries. A capped suffix can overlap the
// next one because native verification need not take the entire proposal.
struct Opening {
    length: usize,
    covered: usize,
    caps: usize,
    resumed: usize,
    previous: Option<(u64, usize)>,
}

impl Opening {
    fn new(name: &str, tokens: &[u32], table: &TokenTable) -> Result<Self> {
        let digits = name.strip_prefix('f').ok_or(FIXTURE)?;
        if digits.len() != 248 || !digits.bytes().all(|ch| matches!(ch, b'1' | b'2')) {
            return Err(FIXTURE);
        }
        let expected = format!("<tool_call>\n<function={name}>\n");
        let ids: Vec<u32> = digits.bytes().map(|ch| if ch == b'1' { 16 } else { 17 }).collect();
        if !table.raw(tokens)?.starts_with(expected.as_bytes())
            || !tokens.windows(ids.len()).any(|window| window == ids)
        {
            return Err(Fault::Fail("forced opening differs from fixture"));
        }
        let mut bytes = 0;
        let mut length = 0;
        for token in tokens {
            bytes += table.raw(std::slice::from_ref(token))?.len();
            length += 1;
            if bytes >= expected.len() {
                break;
            }
        }
        Ok(Self { length, covered: 0, caps: 0, resumed: 0, previous: None })
    }

    fn observe(&mut self, batch: &Batch<'_>, tokens: &[u32]) -> Result<()> {
        let pending = tokens.strip_prefix(batch.commits).ok_or(BAD)?;
        for row in &batch.rows {
            if row.rejected || (row.path.is_empty() && batch.rows.len() > 1) {
                continue;
            }
            let Some(rest) = pending.strip_prefix(row.path.as_slice()) else { continue };
            let offset = tokens.len() - rest.len();
            if offset >= self.length {
                continue;
            }
            if !rest.starts_with(&row.forced) {
                return Err(Fault::Fail("forced row skipped or changed a committed token"));
            }
            let end = offset + row.forced.len();
            if self.length - offset > CAP && row.forced.len() != CAP {
                if self.caps == 0 && row.forced.is_empty() {
                    return Err(Fault::Blocked("overlong opening did not activate"));
                }
                return Err(Fault::Fail("uncapped or short deterministic opening"));
            }
            if row.forced.len() == CAP {
                self.caps += 1;
            }
            if row.forced.is_empty() {
                continue;
            }
            if offset > self.covered {
                return Err(Fault::Fail("gap in forced opening"));
            }
            if self.previous.is_some_and(|(id, start)| id != batch.id && offset > start)
                && end > self.covered
            {
                self.resumed += 1;
            }
            self.previous = Some((batch.id, offset));
            self.covered = self.covered.max(end);
        }
        Ok(())
    }
}

pub(super) fn compare(data: &Value, checks: &mut Checks) -> Result<()> {
    for key in ["tree", "forced"] {
        let ledger = data.get(key).ok_or(MISSING)?;
        checks.require(number(ledger, "/maximum")? <= CAP as u64
            && number(ledger, "/slowest_ns")? <= 5_000_000_000,
            "mask geometry or deadline")?;
    }
    checks.require(number(data, "/tree/engine")? != number(data, "/forced/engine")?,
        "reused schema request identity")?;
    checks.witness(number(data, "/opening")? > CAP as u64 && number(data, "/caps")? > 0,
        "overlong opening did not activate")?;
    checks.require(number(data, "/resumed")? > 0
        && number(data, "/covered")? >= number(data, "/opening")?,
        "forced opening failed to resume")?;
    checks.witness(number(data, "/tree/rejected")? + number(data, "/forced/rejected")? > 0,
        "no inherited rejected branch")?;
    checks.witness(data.get("fork").is_some_and(Value::is_object), "missing live sibling fork")?;
    checks.require(data.pointer("/fork/expected") == Some(&json!(DIGITS))
        && number(data, "/fork/observed/0")? == number(data, "/fork/expected/0")?,
        "wrong parent mask")?;
    let parent = number(data, "/fork/observed/0")?;
    let left = number(data, "/fork/observed/1")?;
    let right = number(data, "/fork/observed/2")?;
    checks.require(number(data, "/fork/expected/1")? != parent && left != parent, CHILD)?;
    checks.require(left != right && left == number(data, "/fork/expected/1")?
        && right == number(data, "/fork/expected/2")?, SIBLING)
}

pub(super) fn mutate(data: &mut Value, reason: &str) -> Result<()> {
    let observed = data.pointer_mut("/fork/observed").and_then(Value::as_array_mut).ok_or(MISSING)?;
    let [parent, left, right] = observed.as_mut_slice() else { return Err(MISSING) };
    match reason {
        SIBLING if left != right => std::mem::swap(left, right),
        CHILD if left != parent => left.clone_from(parent),
        _ => return Err(MISSING),
    }
    Ok(())
}
