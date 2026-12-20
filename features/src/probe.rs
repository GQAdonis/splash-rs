//! Whether a TCP port answers on an address of this Mac.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use tokio::net::TcpStream;

use crate::error::SupportError;
use crate::fixtures;

/// A documentation address (TEST-NET-1). Connecting a UDP socket to it sends
/// nothing; it makes the system choose the outgoing interface.
const ROUTE_PROBE: &str = "192.0.2.1:9";

/// What a TCP connection attempt met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectOutcome {
    /// The connection was refused: nothing listens there.
    Refused,
    /// The connection was accepted.
    Connected,
    /// Nothing answered in time.
    TimedOut,
    /// The attempt failed another way.
    Failed {
        /// The kind of failure.
        kind: String,
    },
}

/// The address SIDE-2 connects to: `SPLASH_P1_PROBE_ADDR` where set, or the
/// IPv4 address of the interface this Mac reaches other machines through.
///
/// # Errors
///
/// [`SupportError::Blocked`] where the variable is not an IPv4 address or
/// this Mac has no non-loopback IPv4 address.
pub fn probe_address() -> Result<Ipv4Addr, SupportError> {
    if let Some(text) = fixtures::probe_address_override() {
        return text.parse().map_err(|_| SupportError::Blocked {
            reason: format!(
                "{} is not an IPv4 address",
                fixtures::PROBE_ADDRESS_VARIABLE
            ),
        });
    }
    non_loopback_ipv4()
}

/// The IPv4 address of the interface this Mac reaches other machines through.
///
/// # Errors
///
/// [`SupportError::Blocked`] where there is none.
pub fn non_loopback_ipv4() -> Result<Ipv4Addr, SupportError> {
    let blocked = |detail: &str| SupportError::Blocked {
        reason: format!("this Mac has no non-loopback IPv4 address to probe ({detail})"),
    };
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|_| blocked("no UDP socket"))?;
    socket
        .connect(ROUTE_PROBE)
        .map_err(|_| blocked("no route to another network"))?;
    let local = socket.local_addr().map_err(|_| blocked("no local address"))?;
    match local.ip() {
        IpAddr::V4(address) if !address.is_loopback() && !address.is_unspecified() => Ok(address),
        _ => Err(blocked("the outgoing address is loopback")),
    }
}

/// Tries one TCP connection to `address`.
pub async fn connect(address: SocketAddr, limit: Duration) -> ConnectOutcome {
    match tokio::time::timeout(limit, TcpStream::connect(address)).await {
        Err(_) => ConnectOutcome::TimedOut,
        Ok(Ok(_)) => ConnectOutcome::Connected,
        Ok(Err(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
            ConnectOutcome::Refused
        }
        Ok(Err(error)) => ConnectOutcome::Failed {
            kind: format!("{:?}", error.kind()),
        },
    }
}
