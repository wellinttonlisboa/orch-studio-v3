//! [`CompleteDevicePairingQuery`].

/// Redeems a pairing code from a new client.
#[derive(Debug, Clone)]
pub struct CompleteDevicePairingQuery {
    /// Operator-visible pairing code.
    pub code: String,
    /// Display name for the device.
    pub name: String,
    /// Platform label (ios, android, web, ...).
    pub platform: String,
}
