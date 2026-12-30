//! [`QueuedRequest`].

use super::{RequestQueueId, RequestWorkType};
use crate::ProjectId;

/// A request that waits until the plan of its agent is below 90%, or until a person starts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedRequest {
    /// Id of the request.
    pub id: RequestQueueId,
    /// Project it is for.
    pub project_id: ProjectId,
    /// What the agent should do.
    pub work_type: RequestWorkType,
    /// CLI that should do it.
    pub provider_slug: String,
    /// Words of the person.
    pub prompt: String,
    /// When it was queued.
    pub queued_at_unix_ms: u64,
}

/// Above this share of a plan, a request waits.
pub const PLAN_QUEUE_PERCENT: f64 = 90.0;

/// Whether any known window of the plan is above [`PLAN_QUEUE_PERCENT`].
#[must_use]
pub fn plan_is_above_queue(used_percents: impl IntoIterator<Item = f64>) -> bool {
    used_percents.into_iter().any(|own| own > PLAN_QUEUE_PERCENT)
}

#[cfg(test)]
mod tests {
    use super::plan_is_above_queue;

    #[test]
    fn a_plan_at_ninety_still_starts() {
        assert!(!plan_is_above_queue([90.0, 12.0]));
        assert!(plan_is_above_queue([90.1]));
    }
}
