//! [`VerifyDeviceTokenQuery`].

/// Input for bearer token verification.
#[derive(Debug, Clone)]
pub struct VerifyDeviceTokenQuery {
    /// Raw bearer token from the Authorization header.
    pub bearer_token: String,
}
