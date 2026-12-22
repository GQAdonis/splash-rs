//! Select a subinterval of the pre-armed observer. Closing a window never
//! starts tracing, and waiting for the OS record never occupies an executor.
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::{Context, Fault, Result};
use crate::p2a::coverage;

const MISSING: Fault = Fault::Blocked("missing schema network coverage");

pub(super) fn now() -> Result<u64> {
    SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| MISSING)?
        .as_nanos().try_into().map_err(|_| MISSING)
}

pub(super) async fn monitor(_ctx: &Context, start_ns: u64) -> Result<Value> {
    let end_ns = now()?;
    tokio::task::spawn_blocking(move || coverage::network(start_ns, end_ns))
        .await.map_err(|_| MISSING)?
}
