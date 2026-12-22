//! Separate held body bytes, response leases, and raw connection holders.
//! A client connection by itself is never evidence of a reservation.
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use splash_api::{AdmissionState as A, ConnectionState as C};
use splash_core::{FrameType, Observation as Core, WorkerStage};

use super::cases::{follow, successful};
use super::clocks::micros;
use super::raw::{Peer, closed, head, last, request, reserved, wait};
use super::{BRANCH, Checks, Fault, LEAK, Live, MIB, MISSING, PREMATURE, Result, Snapshot};

const SHORT: Duration = Duration::from_secs(2);

fn held(s: &Snapshot, peers: &[Peer], initial: usize) -> Result<usize> {
    let mut sum = initial;
    for (i, peer) in peers.iter().enumerate() {
        let r = request(s, peer.port)?;
        let position = i + 1 + usize::from(initial != 0);
        if last(s, peer.port).ok_or(MISSING)?.state != C::Serving
            || !r.admission.iter().any(|a| matches!(a.state, A::Acquired { slots } if slots == position))
        {
            return Err(MISSING);
        }
        if !r.core.is_empty() || !r.frames.is_empty() || r.admission.iter().any(|a| {
            matches!(a.state, A::Uploaded { .. } | A::Released { .. } | A::Finished { .. })
        }) {
            return Err(Fault::Fail("pending upload advanced without a body"));
        }
        let (bytes, total) = r.admission.iter().find_map(|e| match e.state {
            A::Reserved { bytes, total } => Some((bytes, total)),
            _ => None,
        }).ok_or(MISSING)?;
        sum = sum.checked_add(bytes).ok_or(MISSING)?;
        if sum != total {
            return Err(Fault::Fail(BRANCH));
        }
    }
    Ok(sum)
}

async fn overload(
    live: &Live<'_>, length: usize, slots: usize, retained_job: Option<u16>,
) -> Result<u32> {
    let mut peer = Peer::post(live, length).await?;
    let barrier = wait(live, Instant::now() + SHORT, |s| {
        request(s, peer.port).is_ok_and(|r| r.admission.iter().any(|a| {
            matches!(a.state, A::Reserved { .. } | A::Responding { .. })
        }))
    }).await?;
    if let Some(port) = retained_job {
        let job = request(&barrier, port)?;
        if job.admission.iter().any(|a| matches!(a.state, A::Released { .. })) {
            if job.count(FrameType::Done) == 0 {
                return Err(Fault::Fail(PREMATURE));
            }
            return Err(MISSING);
        }
    }
    if request(&barrier, peer.port)?.admission.iter().any(|a| matches!(a.state, A::Reserved { .. })) {
        return Err(Fault::Fail("excess request admitted"));
    }
    let reply = peer.reply().await?;
    reply.verify(503)?;
    let port = peer.port;
    drop(peer);
    let s = closed(live, &[port], reply.at).await?;
    let r = request(&s, port)?;
    let acquired = r.admission.iter().find_map(|a| match a.state {
        A::Acquired { slots } => Some(slots),
        _ => None,
    });
    if acquired != (slots < 32).then_some(slots + 1)
        || r.admission.iter().any(|a| matches!(a.state, A::Reserved { .. } | A::Uploaded { .. }))
        || !r.frames.is_empty() || !r.core.is_empty()
    {
        return Err(Fault::Fail("overload at wrong admission layer"));
    }
    reply.retry.ok_or(MISSING)
}

async fn disconnect(live: &Live<'_>, peers: Vec<Peer>) -> Result<Snapshot> {
    let ports: Vec<_> = peers.iter().map(|p| p.port).collect();
    let start = Instant::now();
    drop(peers);
    let s = closed(live, &ports, start).await?;
    for port in ports {
        if last(&s, port).ok_or(MISSING)?.state != C::Released {
            return Err(Fault::Fail("peer did not release on disconnect"));
        }
    }
    Ok(s)
}

async fn release_uploads(live: &Live<'_>, peers: Vec<Peer>) -> Result<usize> {
    let ports: Vec<_> = peers.iter().map(|p| p.port).collect();
    let s = disconnect(live, peers).await?;
    live.observer.ensure_released()?;
    if s.connections.last().ok_or(MISSING)?.holders != 0 {
        return Err(Fault::Fail("holders remain after disconnect"));
    }
    // No intervening acquisitions. Atomic totals decrease, even if two
    // concurrent destructors publish callbacks in the reverse order.
    let mut totals = Vec::new();
    for port in ports {
        let r = request(&s, port)?;
        if !r.frames.is_empty() || !r.core.is_empty() {
            return Err(Fault::Fail("disconnected upload reached generation"));
        }
        totals.push(r.admission.iter().find_map(|a| match a.state {
            A::Released { total, .. } => Some(total),
            _ => None,
        }).ok_or(MISSING)?);
    }
    totals.into_iter().min().ok_or(MISSING)
}

#[derive(Serialize, Deserialize)]
pub(super) struct Aggregate {
    totals: Vec<usize>,
    pub peak: usize,
    pub remaining: usize,
    retry: u32,
    refill: usize,
}

impl Aggregate {
    pub fn compare(&self, checks: &mut Checks, high: bool) -> Result<()> {
        let expected = if high { vec![256, 512, 640] } else { vec![128, 256, 384, 512] };
        let ceiling = if high { 640 } else { 512 } * MIB;
        checks.require(self.totals == expected.into_iter().map(|n| n * MIB).collect::<Vec<_>>()
            && self.peak == ceiling && self.refill == ceiling, BRANCH)?;
        checks.require(self.remaining == 0, LEAK)?;
        checks.require(self.retry > 0, "missing overload retry")
    }
}

pub(super) async fn aggregate(live: &Live<'_>, seed: &str, high: bool) -> Result<Aggregate> {
    let sizes: &[usize] = if high { &[256, 256, 128] } else { &[128; 4] };
    let mut peers = Vec::new();
    let mut totals = Vec::new();
    let mut client = 0;
    for &size in sizes {
        client += size * MIB;
        let peer = Peer::post(live, size * MIB).await?;
        let s = reserved(live, peer.port).await?;
        peers.push(peer);
        let total = held(&s, &peers, 0)?;
        if total != client {
            return Err(Fault::Fail(BRANCH));
        }
        totals.push(total);
    }
    let retry = overload(live, 1, peers.len(), None).await?;
    let peak = held(&live.observer.snapshot()?, &peers, 0)?;
    let remaining = release_uploads(live, peers).await?;
    if remaining != 0 {
        return Err(Fault::Fail(LEAK));
    }
    let mut fill = Vec::new();
    for &size in sizes {
        let peer = Peer::post(live, size * MIB).await?;
        reserved(live, peer.port).await?;
        fill.push(peer);
    }
    let refill = held(&live.observer.snapshot()?, &fill, 0)?;
    if release_uploads(live, fill).await? != 0 {
        return Err(Fault::Fail(LEAK));
    }
    follow(live, seed).await?;
    let result = Aggregate { totals, peak, remaining, retry, refill };
    result.compare(&mut Checks::default(), high)?;
    Ok(result)
}

#[derive(Serialize, Deserialize)]
pub(super) struct Retention {
    body: usize,
    charge: usize,
    sum: usize,
    fillers: usize,
    retry: u32,
    pub last_consumer_us: u64,
    pub release_us: u64,
    capacity_us: u64,
    readmitted_us: u64,
    remaining: usize,
}

impl Retention {
    pub fn compare(&self, checks: &mut Checks) -> Result<()> {
        checks.require(self.body > self.charge && self.charge == 267
            && self.sum == 512 * MIB && self.fillers + self.charge == self.sum
            && self.retry > 0, "wrong compact schema accounting or missing refusal")?;
        checks.require(self.release_us >= self.last_consumer_us, PREMATURE)?;
        checks.require(self.release_us <= self.capacity_us && self.capacity_us <= self.readmitted_us
            && self.readmitted_us - self.last_consumer_us <= 2_000_000,
            "retained byte readmission delayed")?;
        checks.require(self.remaining == 0, LEAK)
    }
}

pub(super) async fn retained(
    live: &Live<'_>, seed: &str, inputs: &Value, schema: &Value,
) -> Result<Retention> {
    let job = schema.get("request").ok_or(MISSING)?;
    let format = job.get("response_format").ok_or(MISSING)?;
    let compact = serde_json::to_string(&[format]).map_err(|_| MISSING)?;
    if Some(compact.as_str()) != inputs.pointer("/retained/encoded").and_then(Value::as_str)
        || compact.len() != 267 || job.get("tools").is_some() || job.get("stop").is_some()
    {
        return Err(MISSING);
    }
    let body = serde_json::to_vec(job).map_err(|_| MISSING)?;
    let lengths = [128 * MIB, 128 * MIB, 128 * MIB, 128 * MIB - compact.len()];
    // Preconnect before starting the short native turn. Deliver no filler
    // headers until the charge exchange is independently visible.
    let mut peers = Vec::new();
    for _ in lengths {
        peers.push(Peer::connect(live, false).await?);
    }
    let mut job = Peer::post(live, body.len()).await?;
    let port = job.port;
    job.write(&body).await?;
    let s = wait(live, Instant::now() + Duration::from_secs(30), |s| {
        request(s, port).is_ok_and(|r| r.admission.iter().any(|a| matches!(a.state,
            A::Retained { .. } | A::Responding { .. })))
    }).await?;
    let r = request(&s, port)?;
    let retained_at = r.admission.iter().find(|a| matches!(a.state, A::Retained { .. }))
        .ok_or(MISSING)?;
    let A::Retained { bytes: charge, total } = retained_at.state else { return Err(MISSING) };
    if charge != compact.len() || total != charge
        || !r.admission.iter().any(|a| matches!(a.state,
            A::Reserved { bytes, total } if bytes == body.len() && total == bytes))
        || !r.admission.iter().any(|a| matches!(a.state, A::Uploaded { bytes } if bytes == body.len()))
    {
        return Err(Fault::Fail("incorrect upload to retention exchange"));
    }
    let mut sum = charge;
    for (peer, size) in peers.iter_mut().zip(lengths) {
        peer.write(head(live, size).as_bytes()).await?;
        let barrier = reserved(live, peer.port).await?;
        let active = request(&barrier, port)?;
        if active.admission.iter().any(|a| matches!(a.state, A::Released { .. })) {
            return Err(MISSING);
        }
        sum += size;
    }
    let now = live.observer.snapshot()?;
    if held(&now, &peers, charge)? != sum {
        return Err(Fault::Fail("incorrect filler accounting"));
    }
    if request(&now, port)?.count(FrameType::Done) != 0 {
        return Err(MISSING);
    }
    let retry = overload(live, 1, 5, Some(port)).await?;
    let refused = Instant::now();
    let response = job.reply().await?;
    drop(job);
    let s = closed(live, &[port], response.at).await?;
    successful(&s, port, &response)?;
    let r = request(&s, port)?;
    let consumer = r.core.iter().find_map(|(at, event)| {
        matches!(event, Core::WorkerReleased(WorkerStage::Finalize)).then_some(*at)
    }).ok_or(MISSING)?;
    let capacity = r.core.iter().find_map(|(at, event)| {
        matches!(event, Core::CapacityReleased).then_some(*at)
    }).ok_or(MISSING)?;
    let (release, fillers) = r.admission.iter().find_map(|a| match a.state {
        A::Released { bytes, total } if bytes == charge => Some((a.at, total)),
        _ => None,
    }).ok_or(MISSING)?;
    if release < consumer {
        return Err(Fault::Fail(PREMATURE));
    }
    if refused >= consumer {
        return Err(MISSING);
    }
    let extra = Peer::post(live, 1).await?;
    let s = reserved(live, extra.port).await?;
    held(&s, &peers, charge)?;
    let admitted = request(&s, extra.port)?.admission.iter().find_map(|a| match a.state {
        A::Reserved { bytes: 1, total } if total == fillers + 1 => Some(a.at),
        _ => None,
    }).ok_or(MISSING)?;
    peers.push(extra);
    let remaining = release_uploads(live, peers).await?;
    let result = Retention {
        body: body.len(), charge, sum, fillers, retry,
        last_consumer_us: micros(consumer, retained_at.at)?,
        release_us: micros(release, retained_at.at)?,
        capacity_us: micros(capacity, retained_at.at)?,
        readmitted_us: micros(admitted, retained_at.at)?,
        remaining,
    };
    result.compare(&mut Checks::default())?;
    follow(live, seed).await?;
    Ok(result)
}

#[derive(Serialize, Deserialize)]
pub(super) struct Saturation {
    active: usize,
    outstanding: usize,
    retry: u32,
    controls: [u16; 2],
    waiters: Vec<u64>,
    displaced: u64,
    replacement: u64,
    eviction_status: u16,
    holders: usize,
    refill: usize,
    final_holders: usize,
}

impl Saturation {
    pub fn compare(&self, checks: &mut Checks) -> Result<()> {
        checks.witness(self.active == 32 && self.outstanding == 32,
            "missing slow response interval")?;
        checks.require(self.retry > 0 && self.controls == [200, 200],
            "generation pressure blocked control traffic")?;
        checks.witness(self.waiters.len() == 64
            && self.waiters.windows(2).all(|pair| matches!(pair, [a, b] if a < b)),
            "missing partial head identities")?;
        checks.require(self.waiters.first() == Some(&self.displaced)
            && self.waiters.last().is_some_and(|&seq| seq < self.replacement)
            && self.eviction_status == 503 && self.holders == 96
            && self.refill == 96 && self.final_holders == 0,
            "incorrect eviction or refill")
    }
}

async fn control(live: &Live<'_>, path: &str, field: &str, value: &str) -> Result<u16> {
    let mut peer = Peer::connect(live, false).await?;
    let get = format!("GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n", live.addr);
    peer.write(get.as_bytes()).await?;
    let reply = peer.reply().await?;
    reply.verify(200)?;
    let port = peer.port;
    drop(peer);
    let s = closed(live, &[port], reply.at).await?;
    if reply.data.pointer(field).and_then(Value::as_str) != Some(value)
        || !request(&s, port)?.frames.is_empty()
    {
        return Err(Fault::Fail("incorrect pressure control response"));
    }
    Ok(reply.status)
}

fn active(s: &Snapshot, readers: &[Peer]) -> Result<usize> {
    let mut leases = 0;
    for peer in readers {
        let r = request(s, peer.port)?;
        if !r.admission.iter().any(|a| matches!(a.state, A::Responding { status: 200 }))
            || r.admission.iter().any(|a| matches!(a.state, A::Finished { .. }))
            || last(s, peer.port).ok_or(MISSING)?.state != C::Serving
        {
            return Err(MISSING);
        }
        r.engine_id()?;
        leases += 1;
    }
    Ok(leases)
}

async fn partial(live: &Live<'_>, waiting: usize) -> Result<(Peer, u64)> {
    let mut peer = Peer::connect(live, false).await?;
    peer.write(b"GET /health HTTP/1.1\r\nHost: ").await?;
    let s = wait(live, Instant::now() + SHORT, |s| last(s, peer.port).is_some()).await?;
    let entry = last(&s, peer.port).ok_or(MISSING)?;
    if entry.state != C::Waiting || entry.holders != waiting + 32
        || entry.serving != 32 || entry.waiting != waiting || entry.draining != 0
    {
        return Err(Fault::Fail("wrong partial head count"));
    }
    let seq = s.connection_for(peer.port)?;
    Ok((peer, seq))
}

async fn refill(live: &Live<'_>, size: usize) -> Result<(usize, usize)> {
    let mut peers = Vec::new();
    for slots in 1..=32 {
        let peer = Peer::post(live, size).await?;
        let s = reserved(live, peer.port).await?;
        if !request(&s, peer.port)?.admission.iter().any(|a| {
            matches!(a.state, A::Acquired { slots: count } if count == slots)
        }) {
            return Err(Fault::Fail("wrong number of generation slots after release"));
        }
        peers.push(peer);
    }
    for i in 1..=64 {
        peers.push(partial(live, i).await?.0);
    }
    let holders = live.observer.snapshot()?.connections.last().ok_or(MISSING)?.holders;
    let s = disconnect(live, peers).await?;
    live.observer.ensure_released()?;
    Ok((holders, s.connections.last().ok_or(MISSING)?.holders))
}

pub(super) async fn saturation(live: &Live<'_>, seed: &str) -> Result<Saturation> {
    let prefix = seed.strip_suffix('}').ok_or(MISSING)?;
    let body = format!("{prefix},\"stream\":true,\"max_tokens\":4096,\"ignore_eos\":true}}");
    let mut peers = Vec::new();
    // Reserve all sockets before delivering bodies. A 64-job native
    // pending limit leaves headroom even with all 32 readers suspended.
    for slots in 1..=32 {
        let mut peer = Peer::connect(live, true).await?;
        peer.write(head(live, body.len()).as_bytes()).await?;
        let s = reserved(live, peer.port).await?;
        let r = request(&s, peer.port)?;
        if !r.admission.iter().any(|a| matches!(a.state, A::Acquired { slots: n } if n == slots)) {
            return Err(Fault::Fail("incorrect generation slot count"));
        }
        peers.push(peer);
    }
    if held(&live.observer.snapshot()?, &peers, 0)? != body.len() * peers.len() {
        return Err(Fault::Fail("insufficient byte headroom"));
    }
    for peer in &mut peers {
        peer.write(body.as_bytes()).await?;
    }
    for peer in &mut peers {
        peer.stream_started().await?;
    }
    let s = wait(live, Instant::now() + Duration::from_secs(10), |s| {
        peers.iter().all(|p| request(s, p.port).is_ok_and(|r| r.count(FrameType::Request) > 0))
    }).await?;
    let outstanding = active(&s, &peers)?;
    let retry = overload(live, seed.len(), outstanding, None).await?;
    let controls = [
        control(live, "/health", "/status", "ok").await?,
        control(live, "/v1/models", "/data/0/id", &live.model).await?,
    ];
    let mut partials = Vec::new();
    let mut waiters = Vec::new();
    for i in 1..=64 {
        let (peer, seq) = partial(live, i).await?;
        partials.push(peer);
        waiters.push(seq);
    }
    let (newcomer, replacement) = partial(live, 64).await?;
    let mut partials = partials.into_iter();
    let mut oldest = partials.next().ok_or(MISSING)?;
    let eviction = oldest.reply().await?;
    eviction.verify(503)?;
    let s = live.observer.snapshot()?;
    let displaced = last(&s, oldest.port).ok_or(MISSING)?;
    if displaced.state != C::Displaced || displaced.holders != 95
        || s.connections.iter().filter(|e| e.state == C::Displaced).count() != 1
        || partials.as_slice().iter().any(|peer| last(&s, peer.port).is_none_or(|e| e.state != C::Waiting))
    {
        return Err(Fault::Fail("wrong partial head displaced"));
    }
    let holders = last(&s, newcomer.port).ok_or(MISSING)?.holders;
    let active = active(&s, &peers)?;
    drop(oldest);
    peers.extend(partials);
    peers.push(newcomer);
    disconnect(live, peers).await?;
    live.observer.ensure_released()?;
    let (refill, final_holders) = refill(live, seed.len()).await?;
    follow(live, seed).await?;
    let result = Saturation {
        active, outstanding, retry, controls, waiters, displaced: displaced.seq, replacement,
        eviction_status: eviction.status, holders, refill, final_holders,
    };
    result.compare(&mut Checks::default())?;
    Ok(result)
}
