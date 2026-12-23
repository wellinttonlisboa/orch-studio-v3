//! [`RegisterPushSubscriptionOutput`].

use orch_domain::PushSubscription;

/// Result of registering a push subscription.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterPushSubscriptionOutput {
    /// Persisted subscription.
    pub subscription: PushSubscription,
}
