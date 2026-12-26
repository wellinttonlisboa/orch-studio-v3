//! [`SqlitePushSubscriptionRepository`].

use orch_application::notifications::ports::PushSubscriptionRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{DeviceId, PushSubscription, SubscriptionId};

use super::stored_push_subscription::StoredPushSubscription;
use crate::shared::database::{Database, Records};

/// Push subscriptions of this machine.
pub struct SqlitePushSubscriptionRepository {
    subscriptions: Records<StoredPushSubscription>,
}

impl SqlitePushSubscriptionRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { subscriptions: Records::new(database, "push_subscription") }
    }
}

#[async_trait::async_trait]
impl PushSubscriptionRepository for SqlitePushSubscriptionRepository {
    async fn list(&self) -> Result<Vec<PushSubscription>, PortError> {
        self.subscriptions
            .all("")
            .await?
            .into_iter()
            .map(|row| {
                let id = SubscriptionId::new(row.id)
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let device_id = match row.device_id {
                    None => None,
                    Some(raw) => {
                        Some(DeviceId::new(raw).map_err(|e| PortError::Repository(e.to_string()))?)
                    }
                };
                PushSubscription::restore(
                    id,
                    device_id,
                    row.endpoint,
                    row.p256dh,
                    row.auth_secret,
                    row.created_at_unix_ms,
                )
                .map_err(|e| PortError::Repository(e.to_string()))
            })
            .collect()
    }

    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<PushSubscription>, PortError> {
        let items = self.list().await?;
        Ok(items.into_iter().find(|item| item.id() == id))
    }

    async fn save(&self, subscription: &PushSubscription) -> Result<(), PortError> {
        let stored = StoredPushSubscription {
            id: subscription.id().as_str().to_owned(),
            device_id: subscription.device_id().map(|id| id.as_str().to_owned()),
            endpoint: subscription.endpoint().to_owned(),
            p256dh: subscription.p256dh().to_owned(),
            auth_secret: subscription.auth_secret().to_owned(),
            created_at_unix_ms: subscription.created_at_unix_ms(),
        };
        self.subscriptions.save("", subscription.id().as_str(), &stored).await
    }

    async fn remove(&self, id: &SubscriptionId) -> Result<(), PortError> {
        self.subscriptions.delete("", id.as_str()).await.map(drop)
    }
}
