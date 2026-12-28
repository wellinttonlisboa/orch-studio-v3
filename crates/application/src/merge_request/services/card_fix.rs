//! [`CardFix`].

use domain::{AgentRunOwner, AgentRunSnapshot, CardId, CardStage, ProjectId};

use crate::agent_profile::use_cases::{ResolveStageExecutionHandler, ResolveStageExecutionQuery};
use crate::agent_run::ports::{AgentRunExecutor, AgentRunRegistry, NewAgentRun};
use crate::board::ports::BoardRepository;
use crate::board::use_cases::start_run_in_edit::{ensure_no_active_run, start_run_in_edit};
use crate::shared::ports::PortError;

/// Starts the agent of the implementation to solve something in the branch of a card.
pub struct CardFix<'a> {
    /// Boards.
    pub boards: &'a dyn BoardRepository,
    /// Runs agents.
    pub executor: &'a dyn AgentRunExecutor,
    /// Agents at work.
    pub runs: &'a dyn AgentRunRegistry,
    /// Agent of the stage.
    pub execution: ResolveStageExecutionHandler<'a>,
}

impl CardFix<'_> {
    /// Takes the card back to the implementation and starts the agent in `folder`.
    pub async fn start(
        &self,
        project_id: ProjectId,
        card_id: &CardId,
        folder: String,
        prompt: String,
    ) -> Result<AgentRunSnapshot, PortError> {
        let stage = CardStage::Implement;
        let execution = self
            .execution
            .handle(ResolveStageExecutionQuery {
                project_id: project_id.as_str().to_owned(),
                card_id: card_id.clone(),
                stage,
                profile_slug: None,
                provider_slug: None,
            })
            .await?;
        let mut edit = self.boards.edit(&project_id).await?;
        let card = edit
            .board_mut()
            .card_mut(card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?;
        ensure_no_active_run(self.runs, &project_id, card_id, card.title()).await?;
        if card.stage() == CardStage::Done {
            let subject = card.title().to_owned();
            return Err(PortError::Refused { code: "card.already_delivered", subject });
        }
        card.go_to(stage).map_err(PortError::rejected)?;
        start_run_in_edit(
            edit,
            self.executor,
            NewAgentRun {
                id: self.executor.next_id()?,
                project_id,
                owner: AgentRunOwner::Card(card_id.clone()),
                stage: Some(stage),
                working_directory: folder,
                task: execution.into_task(prompt),
            },
        )
        .await
    }
}
