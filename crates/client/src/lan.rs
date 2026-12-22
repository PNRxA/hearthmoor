//! How friends on the same network can reach us.

use std::net::{IpAddr, UdpSocket};

/// This computer's address on the local network. Asks the routing table; nothing is sent.
pub fn address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    // Any address beyond this computer will do.
    socket.connect("192.0.2.1:9").ok()?;
    socket
        .local_addr()
        .ok()
        .map(|a| a.ip())
        .filter(|ip| !ip.is_unspecified())
}
