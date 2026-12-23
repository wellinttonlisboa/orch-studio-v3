//! [`RemovePushSubscriptionHandler`].

use orch_domain::SubscriptionId;

use super::output::RemovePushSubscriptionOutput;
use super::query::RemovePushSubscriptionQuery;
use crate::notifications::ports::PushSubscriptionRepository;
use crate::shared::ports::PortError;

/// Removes a web push subscription by id.
pub struct RemovePushSubscriptionHandler<'a> {
    repo: &'a dyn PushSubscriptionRepository,
}

impl<'a> RemovePushSubscriptionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(repo: &'a dyn PushSubscriptionRepository) -> Self {
        Self { repo }
    }

    /// Deletes the subscription when it exists.
    pub async fn handle(
        &self,
        query: RemovePushSubscriptionQuery,
    ) -> Result<RemovePushSubscriptionOutput, PortError> {
        let id = SubscriptionId::new(query.subscription_id)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        if self.repo.find_by_id(&id).await?.is_none() {
            return Err(PortError::NotFound("subscription not found".into()));
        }
        self.repo.remove(&id).await?;
        Ok(RemovePushSubscriptionOutput)
    }
}
