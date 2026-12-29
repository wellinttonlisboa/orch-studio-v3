//! Wire type of a request that waits.

use application::request_queue::use_cases::QueuedRequestStanding;
use domain::QueuedRequest;
use serde::{Deserialize, Serialize};
use specta::Type;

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
}
