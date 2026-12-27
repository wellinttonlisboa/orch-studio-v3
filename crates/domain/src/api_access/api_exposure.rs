//! [`ApiExposure`].

use std::net::IpAddr;

/// Which network the API listens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiExposure {
    /// Reachable from this machine only.
    Loopback,
    /// Reachable from other machines.
    Network,
}

impl ApiExposure {
    /// Derives the exposure from the listen address.
    pub const fn from_listen_ip(ip: IpAddr) -> Self {
        if ip.is_loopback() { Self::Loopback } else { Self::Network }
    }
}
