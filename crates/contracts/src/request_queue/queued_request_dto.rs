//! Wire type of a request that waits.

use application::request_queue::use_cases::QueuedRequestStanding;
use domain::QueuedRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::queued_attachment_dto::QueuedAttachmentDto;

/// A request that waits for a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct QueuedRequestDto {
    /// Id of the request.
    pub id: String,
    /// Project it is for.
    pub project_id: String,
    /// `card`, `chat` or `quick_task`.
    pub work_type: String,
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
    pub attachments: Vec<QueuedAttachmentDto>,
    /// `waiting` or `failed`.
    pub status: String,
    /// Why it could not start, when it failed.
    pub failure_code: Option<String>,
    /// What the failure names, when it names something.
    pub failure_subject: Option<String>,
    /// When it was queued.
    pub queued_at_unix_ms: u64,
    /// Place in the queue, from 1.
    pub position: u32,
}

impl From<QueuedRequestStanding> for QueuedRequestDto {
    fn from(value: QueuedRequestStanding) -> Self {
        Self::from_request(value.request, value.position)
    }
}

impl QueuedRequestDto {
    /// A request with its place.
    #[must_use]
    pub fn from_request(request: QueuedRequest, position: u32) -> Self {
        Self {
            id: request.id.as_str().to_owned(),
            project_id: request.project_id.as_str().to_owned(),
            work_type: request.work_type.as_str().to_owned(),
            provider_slug: request.provider_slug,
            prompt: request.prompt,
            model_id: request.model_id,
            reasoning_effort: request.reasoning_effort,
            permission_ceiling: request.permission_ceiling,
            attachments: request.attachments.into_iter().map(Into::into).collect(),
            status: request.status.as_str().to_owned(),
            failure_code: request.failure_code,
            failure_subject: request.failure_subject,
            queued_at_unix_ms: request.queued_at_unix_ms,
            position,
        }
    }
}

/// What a dispatch answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DispatchRequestDto {
    /// `queued` or `started`.
    pub status: String,
    /// The request, when it waits.
    pub queued: Option<QueuedRequestDto>,
    /// Card that was created, when the work is a card.
    pub card_id: Option<String>,
    /// Conversation that was created, when the work is a chat or a quick task.
    pub session_id: Option<String>,
    /// Run that began, when the work started.
    pub run_id: Option<String>,
}

/// Whether a request can start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PreflightRequestDto {
    /// Whether the work can start.
    pub ready: bool,
    /// Why it cannot, when it cannot.
    pub code: Option<String>,
}
