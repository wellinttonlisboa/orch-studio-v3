use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PushSubscriptionsFile {
    pub subscriptions: Vec<StoredPushSubscription>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredPushSubscription {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
    pub endpoint: String,
    pub p256dh: String,
    pub auth_secret: String,
    pub created_at_unix_ms: i64,
}
