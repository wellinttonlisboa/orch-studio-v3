//! Push subscription persistence.

use orch_domain::{PushSubscription, SubscriptionId};

use crate::shared::ports::PortError;

/// Web push subscription persistence.
#[async_trait::async_trait]
pub trait PushSubscriptionRepository: Send + Sync {
    /// Lists all stored subscriptions.
    async fn list(&self) -> Result<Vec<PushSubscription>, PortError>;
    /// Loads one subscription by id.
    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<PushSubscription>, PortError>;
    /// Creates or updates a subscription.
    async fn save(&self, subscription: &PushSubscription) -> Result<(), PortError>;
    /// Deletes a subscription by id.
    async fn remove(&self, id: &SubscriptionId) -> Result<(), PortError>;
}
