//! [`QueuedRequest`].

use super::{QueuedAttachment, RequestQueueId, RequestQueueStatus, RequestWorkType};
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
    /// Model to request; none leaves the choice to the provider.
    pub model_id: Option<String>,
    /// Reasoning depth to request; none leaves the choice to the provider.
    pub reasoning_effort: Option<String>,
    /// What the agent may do without asking.
    pub permission_ceiling: String,
    /// What comes with the request.
    pub attachments: Vec<QueuedAttachment>,
    /// Whether it still waits, or stayed after it could not start.
    pub status: RequestQueueStatus,
    /// Why it could not start, when it failed.
    pub failure_code: Option<String>,
    /// What the failure names, when it names something.
    pub failure_subject: Option<String>,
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
