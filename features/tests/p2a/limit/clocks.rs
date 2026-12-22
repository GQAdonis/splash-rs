//! Measure from the last byte for idle, and from the upload start for the
//! length and outer deadlines. Capture client and daemon clocks separately.
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use splash_api::AdmissionState as A;
use tokio::time::sleep;

use super::raw::{Peer, closed, head, request, reserved};
use super::{Checks, Fault, Live, MIB, MISSED, MISSING, Result};

#[derive(Serialize, Deserialize)]
pub(super) struct Clock {
    outer: u32,
    bytes: usize,
    writes: usize,
    received: usize,
    status: u16,
    pub server_us: u64,
    client_us: u64,
    release_us: u64,
    maximum_drift_us: u64,
}

pub(super) fn micros(end: Instant, start: Instant) -> Result<u64> {
    let elapsed = end.checked_duration_since(start).ok_or(MISSING)?;
    u64::try_from(elapsed.as_micros()).map_err(|_| MISSING)
}

impl Clock {
    pub fn compare(&self, checks: &mut Checks, target: u32) -> Result<()> {
        let idle = target == 30;
        let bytes = if idle { 1 } else { (target as usize - 1) * 1024 };
        checks.witness(self.bytes == bytes && self.received == bytes
            && self.writes == if idle { 1 } else { target as usize - 1 }
            && self.outer == if target == 5 { 5 } else { 60 }
            && self.maximum_drift_us <= 250_000, "unsynchronized upload progress")?;
        checks.require(self.status == 408, "missing upload timeout")?;
        let deadline = u64::from(target) * 1_000_000;
        let bounds = deadline - 250_000..=deadline + 1_000_000;
        checks.require(bounds.contains(&self.server_us) && bounds.contains(&self.client_us), MISSED)?;
        checks.require(self.release_us <= 2_000_000, "upload cleanup exceeded two seconds")
    }
}

pub(super) async fn measure(live: &Live<'_>, outer: u32, target: u32) -> Result<Clock> {
    let idle = target == 30;
    let mut peer = Peer::connect(live, false).await?;
    let header = head(live, MIB);
    let start = Instant::now();
    peer.write(header.as_bytes()).await?;
    let initial = reserved(live, peer.port).await?;
    let row = request(&initial, peer.port)?;
    let reserved_at = row.admission.iter().find_map(|a| {
        matches!(a.state, A::Reserved { bytes: MIB, total: MIB }).then_some(a.at)
    }).ok_or(MISSING)?;
    if micros(reserved_at, start)? > 250_000 {
        return Err(MISSING);
    }

    let mut ticks = Vec::new();
    let writes = if idle { 1 } else { target - 1 };
    let payload = vec![b' '; if idle { 1 } else { 1024 }];
    for second in 1..=writes {
        let planned = start + Duration::from_secs(u64::from(second));
        sleep(planned.saturating_duration_since(Instant::now())).await;
        let sent = Instant::now();
        peer.write(&payload).await?;
        ticks.push((planned, sent));
    }
    let response = peer.reply().await?;
    response.verify(408)?;
    let port = peer.port;
    drop(peer);
    let s = closed(live, &[port], response.at).await?;
    let r = request(&s, port)?;
    if !r.frames.is_empty() || !r.core.is_empty() {
        return Err(Fault::Fail("incomplete upload reached generation"));
    }
    let mut received = 0;
    let mut next = ticks.iter();
    let mut last = None;
    let mut maximum_drift_us = 0;
    let mut timeout = None;
    let mut released = None;
    let mut finished = None;
    for event in &r.admission {
        match event.state {
            A::Uploaded { bytes } => {
                if bytes <= received || bytes > ticks.len() * payload.len() {
                    return Err(Fault::Fail("incorrect upload progress"));
                }
                received = bytes;
                if bytes.is_multiple_of(payload.len()) {
                    let (planned, sent) = next.next().ok_or(MISSING)?;
                    maximum_drift_us = maximum_drift_us.max(micros(event.at, *planned)?);
                    micros(event.at, *sent)?;
                    last = Some((event.at, *sent));
                }
            }
            A::Responding { status: 408 } => timeout = Some(event.at),
            A::Released { bytes: MIB, total: 0 } => released = Some(event.at),
            A::Finished { slots: 0 } => finished = Some(event.at),
            _ => {}
        }
    }
    let timeout = timeout.ok_or(MISSING)?;
    let (last_server, last_client) = last.ok_or(MISSING)?;
    let release = released.ok_or(MISSING)?;
    let finish = finished.ok_or(MISSING)?;
    // An upload error drops its charge just before selecting the HTTP error.
    // Both effects must be adjacent to the measured timeout.
    let release_us = micros(release.max(timeout), release.min(timeout))?
        .max(micros(finish, timeout)?);
    Ok(Clock {
        outer, status: response.status, received, bytes: ticks.len() * payload.len(),
        writes: ticks.len(), release_us, maximum_drift_us,
        server_us: micros(timeout, if idle { last_server } else { reserved_at })?,
        client_us: micros(response.at, if idle { last_client } else { start })?,
    })
}
