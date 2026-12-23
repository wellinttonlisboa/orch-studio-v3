//! [`RemovePushSubscriptionQuery`].

/// Input for deleting a push subscription.
#[derive(Debug, Clone)]
pub struct RemovePushSubscriptionQuery {
    /// Subscription id to remove.
    pub subscription_id: String,
}
