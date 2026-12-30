//! [`choice_of`].

use domain::QueuedRequest;

use super::queued_choice::QueuedChoice;

/// The model, effort, permission and attachments that a queued request kept.
#[must_use]
pub fn choice_of(request: &QueuedRequest) -> QueuedChoice {
    QueuedChoice {
        model_id: request.model_id.clone(),
        reasoning_effort: request.reasoning_effort.clone(),
        permission_ceiling: request.permission_ceiling.clone(),
        attachments: request.attachments.clone(),
    }
}
