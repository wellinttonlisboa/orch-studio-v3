//! [`RevokeDeviceQuery`].

/// Input for revoking a paired device.
#[derive(Debug, Clone)]
pub struct RevokeDeviceQuery {
    /// Device id to revoke.
    pub device_id: String,
}
