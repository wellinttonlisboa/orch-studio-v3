use orch_domain::PushSubscription;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListPushSubscriptionsOutput {
    pub subscriptions: Vec<PushSubscription>,
}
