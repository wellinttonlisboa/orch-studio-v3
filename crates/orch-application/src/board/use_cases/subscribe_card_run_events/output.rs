//! Subscription handle for card run events.

use orch_domain::AgentRunEvent;
use tokio::sync::broadcast;

/// Bounded receiver for agent run events.
pub struct SubscribeCardRunEventsOutput {
    pub receiver: broadcast::Receiver<AgentRunEvent>,
}
