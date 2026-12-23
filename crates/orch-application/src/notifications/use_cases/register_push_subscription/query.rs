#[derive(Debug, Clone)]
pub struct RegisterPushSubscriptionQuery {
    pub endpoint: String,
    pub p256dh: String,
    pub auth_secret: String,
    pub device_id: Option<String>,
}
