//! [`PushSubscription`] web push endpoint registration.

use super::error::NotificationError;
use super::subscription_id::SubscriptionId;
use crate::devices::DeviceId;

/// Stored browser push subscription keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushSubscription {
    id: SubscriptionId,
    device_id: Option<DeviceId>,
    endpoint: String,
    p256dh: String,
    auth_secret: String,
    created_at_unix_ms: i64,
}

impl PushSubscription {
    /// Registers a new subscription.
    pub fn new(
        id: SubscriptionId,
        device_id: Option<DeviceId>,
        endpoint: impl Into<String>,
        p256dh: impl Into<String>,
        auth_secret: impl Into<String>,
        created_at_unix_ms: i64,
    ) -> Result<Self, NotificationError> {
        let endpoint = endpoint.into();
        validate_https_endpoint(&endpoint)?;
        let p256dh = p256dh.into();
        let auth_secret = auth_secret.into();
        if p256dh.trim().is_empty() {
            return Err(NotificationError::InvalidPushKey(p256dh));
        }
        if auth_secret.trim().is_empty() {
            return Err(NotificationError::InvalidPushKey(auth_secret));
        }
        Ok(Self { id, device_id, endpoint, p256dh, auth_secret, created_at_unix_ms })
    }

    /// Rehydrates from persistence.
    pub fn restore(
        id: SubscriptionId,
        device_id: Option<DeviceId>,
        endpoint: String,
        p256dh: String,
        auth_secret: String,
        created_at_unix_ms: i64,
    ) -> Result<Self, NotificationError> {
        validate_https_endpoint(&endpoint)?;
        Ok(Self { id, device_id, endpoint, p256dh, auth_secret, created_at_unix_ms })
    }

    /// Stable subscription id.
    #[must_use]
    pub fn id(&self) -> &SubscriptionId {
        &self.id
    }

    /// Optional owning paired device.
    #[must_use]
    pub fn device_id(&self) -> Option<&DeviceId> {
        self.device_id.as_ref()
    }

    /// Browser push service URL.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Client public key (base64).
    #[must_use]
    pub fn p256dh(&self) -> &str {
        &self.p256dh
    }

    /// Auth secret (base64).
    #[must_use]
    pub fn auth_secret(&self) -> &str {
        &self.auth_secret
    }

    /// Registration time (Unix ms).
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }
}

fn validate_https_endpoint(endpoint: &str) -> Result<(), NotificationError> {
    const PREFIX: &str = "https://";
    if !endpoint.starts_with(PREFIX) {
        return Err(NotificationError::InvalidPushEndpoint(endpoint.to_owned()));
    }
    let host = &endpoint[PREFIX.len()..];
    if host.is_empty() || host.starts_with('/') {
        return Err(NotificationError::InvalidPushEndpoint(endpoint.to_owned()));
    }
    Ok(())
}
