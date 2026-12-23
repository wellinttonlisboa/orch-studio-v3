//! [`RegisterPushSubscriptionQuery`].

/// Input for registering a web push subscription.
#[derive(Debug, Clone)]
pub struct RegisterPushSubscriptionQuery {
    /// Push service endpoint URL.
    pub endpoint: String,
    /// Client public key (base64).
    pub p256dh: String,
    /// Auth secret (base64).
    pub auth_secret: String,
    /// Optional paired device id.
    pub device_id: Option<String>,
}
