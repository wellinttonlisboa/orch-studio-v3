use orch_domain::PushSubscription;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
pub struct PushSubscriptionDto {
    pub id: String,
    pub device_id: Option<String>,
    pub endpoint: String,
    pub p256dh: String,
    pub auth_secret: String,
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

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct RegisterPushSubscriptionBody {
    pub endpoint: String,
    pub p256dh: String,
    pub auth_secret: String,
    pub device_id: Option<String>,
}
