//! [`ListPushSubscriptionsHandler`].

use super::output::ListPushSubscriptionsOutput;
use super::query::ListPushSubscriptionsQuery;
use crate::notifications::ports::PushSubscriptionRepository;
use crate::shared::ports::PortError;

/// Lists registered web push subscriptions.
pub struct ListPushSubscriptionsHandler<'a> {
    repo: &'a dyn PushSubscriptionRepository,
}

impl<'a> ListPushSubscriptionsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(repo: &'a dyn PushSubscriptionRepository) -> Self {
        Self { repo }
    }

    /// Returns subscriptions from the repository.
    pub async fn handle(
        &self,
        _query: ListPushSubscriptionsQuery,
    ) -> Result<ListPushSubscriptionsOutput, PortError> {
        let subscriptions = self.repo.list().await?;
        Ok(ListPushSubscriptionsOutput { subscriptions })
    }
}
