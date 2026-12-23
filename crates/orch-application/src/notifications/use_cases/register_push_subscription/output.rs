use orch_domain::PushSubscription;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterPushSubscriptionOutput {
    pub subscription: PushSubscription,
}
