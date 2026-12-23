//! [`CompleteDevicePairingOutput`].

use orch_domain::DeviceRecord;

/// Pairing result — bearer token is returned exactly once here.
#[derive(Debug, Clone)]
pub struct CompleteDevicePairingOutput {
    /// Persisted device metadata (no plaintext token).
    pub device: DeviceRecord,
    /// Raw bearer token for the `Authorization` header.
    pub bearer_token: String,
}
