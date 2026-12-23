//! Web push subscription contracts.

use orch_domain::PushSubscription;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Stored web push endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PushSubscriptionDto {
    /// Subscription id.
    pub id: String,
    /// Optional paired device id.
    pub device_id: Option<String>,
    /// Push service URL.
    pub endpoint: String,
    /// Client public key (base64).
    pub p256dh: String,
    /// Auth secret (base64).
    pub auth_secret: String,
    /// Created at (Unix ms).
    pub created_at_unix_ms: i64,
}

impl From<PushSubscription> for PushSubscriptionDto {
    fn from(value: PushSubscription) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            device_id: value.device_id().map(|id| id.as_str().to_owned()),
            endpoint: value.endpoint().to_owned(),
            p256dh: value.p256dh().to_owned(),
            auth_secret: value.auth_secret().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
        }
    }
}

/// Body for registering a web push subscription.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RegisterPushSubscriptionBody {
    /// Push service URL.
    pub endpoint: String,
    /// Client public key (base64).
    pub p256dh: String,
    /// Auth secret (base64).
    pub auth_secret: String,
    /// Optional paired device id.
    pub device_id: Option<String>,
}
