//! [`EnqueueRequestHandler`].

use domain::{ProjectId, QueuedRequest, RequestQueueId, RequestQueueStatus, RequestWorkType};

use super::queued_choice::QueuedChoice;
use crate::agent_session::ports::SessionCopies;
use crate::project::ports::ProjectRepository;
use crate::request_queue::ports::RequestQueueRepository;
use crate::request_queue::use_cases::plan_usage_of::plan_is_full;
use crate::shared::ports::{Clock, PortError};
use crate::shared::unique_entity_id::unique_entity_id;
use crate::usage::ports::PlanLimitsReader;

/// A request that may wait.
pub struct EnqueueRequestQuery {
    /// Project it is for.
    pub project_id: String,
    /// `card`, `chat` or `quick_task`.
    pub work_type: String,
    /// CLI that should do it.
    pub provider_slug: String,
    /// Words of the person.
    pub prompt: String,
    /// Model, effort, permission and attachments.
    pub choice: QueuedChoice,
}

/// Whether the request waits, or may start now.
pub enum EnqueueRequestOutput {
    /// The plan is above 90%, so the request waits.
    Queued(QueuedRequest),
    /// The plan is not above 90%, so the caller starts the work.
    Start {
        /// Project it is for.
        project_id: String,
        /// What the agent should do.
        work_type: RequestWorkType,
        /// CLI that should do it.
        provider_slug: String,
        /// Words of the person.
        prompt: String,
        /// Model, effort, permission and attachments.
        choice: QueuedChoice,
    },
}

/// Queues a request when the plan of its agent is above 90%.
pub struct EnqueueRequestHandler<'a> {
    projects: &'a dyn ProjectRepository,
    queue: &'a dyn RequestQueueRepository,
    limits: &'a dyn PlanLimitsReader,
    copies: &'a dyn SessionCopies,
    clock: &'a dyn Clock,
}

impl<'a> EnqueueRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        queue: &'a dyn RequestQueueRepository,
        limits: &'a dyn PlanLimitsReader,
        copies: &'a dyn SessionCopies,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, queue, limits, copies, clock }
    }

    /// Queues the request, or tells the caller to start it.
    pub async fn handle(
        &self,
        query: EnqueueRequestQuery,
    ) -> Result<EnqueueRequestOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let work_type = RequestWorkType::parse(&query.work_type).map_err(PortError::rejected)?;
        let prompt = query.prompt.trim().to_owned();
        if prompt.is_empty() {
            return Err(PortError::invalid("request.invalid_value", "prompt"));
        }
        if query.provider_slug.trim().is_empty() {
            return Err(PortError::invalid("request.invalid_value", "provider_slug"));
        }
        if work_type == RequestWorkType::Chat && !self.copies.has_commit(project.path()).await? {
            return Err(PortError::invalid("session.copy_needs_commit", ""));
        }
        if plan_is_full(self.limits, &query.provider_slug).await? {
            let now = self.clock.unix_millis();
            let id =
                RequestQueueId::new(unique_entity_id("queue", i64::try_from(now).unwrap_or(0)))
                    .map_err(PortError::rejected)?;
            let queued = QueuedRequest {
                id,
                project_id,
                work_type,
                provider_slug: query.provider_slug,
                prompt,
                model_id: query.choice.model_id,
                reasoning_effort: query.choice.reasoning_effort,
                permission_ceiling: query.choice.permission_ceiling,
                attachments: query.choice.attachments,
                status: RequestQueueStatus::Waiting,
                failure_code: None,
                failure_subject: None,
                queued_at_unix_ms: now,
            };
            self.queue.save(&queued).await?;
            return Ok(EnqueueRequestOutput::Queued(queued));
        }
        Ok(EnqueueRequestOutput::Start {
            project_id: project_id.as_str().to_owned(),
            work_type,
            provider_slug: query.provider_slug,
            prompt,
            choice: query.choice,
        })
    }
}
