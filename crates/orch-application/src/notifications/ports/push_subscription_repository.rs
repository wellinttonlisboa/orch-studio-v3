//! Push subscription persistence.

use orch_domain::{PushSubscription, SubscriptionId};

use crate::shared::ports::PortError;

#[async_trait::async_trait]
pub trait PushSubscriptionRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<PushSubscription>, PortError>;
    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<PushSubscription>, PortError>;
    async fn save(&self, subscription: &PushSubscription) -> Result<(), PortError>;
    async fn remove(&self, id: &SubscriptionId) -> Result<(), PortError>;
}
