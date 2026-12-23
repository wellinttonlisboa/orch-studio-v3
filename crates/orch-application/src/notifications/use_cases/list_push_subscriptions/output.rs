//! [`ListPushSubscriptionsOutput`].

use orch_domain::PushSubscription;

/// Result of listing push subscriptions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPushSubscriptionsOutput {
    /// Stored subscriptions.
    pub subscriptions: Vec<PushSubscription>,
}
