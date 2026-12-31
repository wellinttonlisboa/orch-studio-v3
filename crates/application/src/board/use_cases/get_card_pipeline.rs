//! [`GetCardPipelineHandler`].

use crate::agent_run::ports::AgentRunHistory;
use crate::board::ports::{BoardRepository, CardRolloutStore};
use crate::board::situation::CardSituationReader;
use crate::shared::ports::{Clock, PortError};
use domain::{
    AgentRunOwner, Card, CardId, CardPipeline, CardStage, NextCardActivity, PipelineRun, ProjectId,
    project_card_pipeline,
};

/// Which card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardPipelineQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Pipeline of a card, with the card itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardPipelineOutput {
    /// The card.
    pub card: Card,
    /// Stage pipeline.
    pub pipeline: CardPipeline,
    /// Next activity, same as the journey.
    pub next_activity: NextCardActivity,
}

/// Stage pipeline of a card, from the card, its runs, and the rollout.
pub struct GetCardPipelineHandler<'a> {
    boards: &'a dyn BoardRepository,
    situations: CardSituationReader<'a>,
    history: &'a dyn AgentRunHistory,
    rollouts: &'a dyn CardRolloutStore,
    clock: &'a dyn Clock,
}

impl<'a> GetCardPipelineHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        situations: CardSituationReader<'a>,
        history: &'a dyn AgentRunHistory,
        rollouts: &'a dyn CardRolloutStore,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { boards, situations, history, rollouts, clock }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetCardPipelineQuery,
    ) -> Result<GetCardPipelineOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let situation = self.situations.of_project(&project_id).await?.of(card).await?;
        let owner = AgentRunOwner::Card(card_id);
        let history = self.history.list(&project_id, &owner).await?;
        let mut runs: Vec<PipelineRun> = history
            .into_iter()
            .map(|run| PipelineRun {
                stage: run.snapshot.stage(),
                provider_slug: run.snapshot.provider_slug().to_owned(),
                status: run.snapshot.status(),
                started_at_unix_ms: run.snapshot.started_at_unix_ms(),
                finished_at_unix_ms: run.snapshot.finished_at_unix_ms(),
            })
            .collect();
        let live = self.situations.runs.list_for_project(&project_id).await?;
        for snapshot in live {
            if snapshot.card_id() != Some(card.id()) {
                continue;
            }
            if runs.iter().any(|run| {
                run.started_at_unix_ms == snapshot.started_at_unix_ms()
                    && run.provider_slug == snapshot.provider_slug()
            }) {
                continue;
            }
            runs.push(PipelineRun {
                stage: snapshot.stage(),
                provider_slug: snapshot.provider_slug().to_owned(),
                status: snapshot.status(),
                started_at_unix_ms: snapshot.started_at_unix_ms(),
                finished_at_unix_ms: snapshot.finished_at_unix_ms(),
            });
        }
        let rollout = if matches!(card.stage(), CardStage::Release | CardStage::Done) {
            Some(self.rollouts.load(&project_id, card, None).await?)
        } else {
            None
        };
        let pipeline = project_card_pipeline(
            card,
            &runs,
            rollout.as_ref(),
            situation.next_activity.clone(),
            situation.projection.needs_you_reason.is_some(),
            self.clock.unix_millis(),
        );
        Ok(GetCardPipelineOutput {
            card: card.clone(),
            pipeline,
            next_activity: situation.next_activity,
        })
    }
}
