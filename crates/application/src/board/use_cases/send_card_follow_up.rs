//! [`SendCardFollowUpHandler`].

use domain::{AgentRunOwner, CardId, ProjectId};

use super::start_card_run::{StartCardRunHandler, StartCardRunQuery};
use crate::agent_run::ports::AgentRunRegistry;
use crate::board::ports::CardFollowUps;
use crate::shared::ports::PortError;

/// Sends the next follow-up of a card when its agent is idle.
pub struct SendCardFollowUpHandler<'a> {
    follow_ups: &'a dyn CardFollowUps,
    runs: &'a dyn AgentRunRegistry,
    start: StartCardRunHandler<'a>,
}

impl<'a> SendCardFollowUpHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        follow_ups: &'a dyn CardFollowUps,
        runs: &'a dyn AgentRunRegistry,
        start: StartCardRunHandler<'a>,
    ) -> Self {
        Self { follow_ups, runs, start }
    }

    /// Whether a follow-up began a run. Puts it back when the run does not start.
    pub async fn advance(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<bool, PortError> {
        if self.runs.active(project_id, &AgentRunOwner::Card(card_id.clone())).await?.is_some() {
            return Ok(false);
        }
        let Some(follow_up) = self.follow_ups.take_next(project_id, card_id).await? else {
            return Ok(false);
        };
        let query = StartCardRunQuery {
            project_id: project_id.as_str().to_owned(),
            card_id: card_id.as_str().to_owned(),
            stage: None,
            check: None,
            each_task: false,
            profile_slug: None,
            provider_slug: Some(follow_up.provider_slug().to_owned()),
            prompt: Some(follow_up.content().to_owned()),
            model_id: follow_up.model_id().map(str::to_owned),
            reasoning_effort: follow_up.reasoning_effort().map(str::to_owned),
            permission_ceiling: None,
            extra_roots: Vec::new(),
        };
        match self.start.handle(query).await {
            Ok(_) => Ok(true),
            Err(error) => {
                let _ = self.follow_ups.add(project_id, &follow_up).await;
                Err(error)
            }
        }
    }
}
