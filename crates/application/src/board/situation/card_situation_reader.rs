//! [`CardSituationReader`].

use domain::ProjectId;

use super::project_card_situations::ProjectCardSituations;
use crate::agent_run::ports::AgentRunRegistry;
use crate::board::ports::{CardArtifactStore, CardReviewReportStore, CardRolloutStore};
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::shared::ports::PortError;

/// Reads what is going on around the cards of a project.
#[derive(Clone, Copy)]
pub struct CardSituationReader<'a> {
    /// Documents of the cards.
    pub artifacts: &'a dyn CardArtifactStore,
    /// Review evidence.
    pub reports: &'a dyn CardReviewReportStore,
    /// Homologation and production records.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Agent runs.
    pub runs: &'a dyn AgentRunRegistry,
    /// Flow approvals.
    pub approvals: &'a dyn ApprovalRepository,
    /// Questions agents asked.
    pub questions: &'a dyn AgentQuestionRepository,
}

impl<'a> CardSituationReader<'a> {
    /// Loads what the cards of a project share, once for all of them.
    pub async fn of_project(
        self,
        project_id: &ProjectId,
    ) -> Result<ProjectCardSituations<'a>, PortError> {
        Ok(ProjectCardSituations {
            project_id: project_id.clone(),
            approvals: self.approvals.list(project_id).await?,
            questions: self.questions.list(project_id).await?,
            runs: self.runs.list_for_project(project_id).await?,
            reader: self,
        })
    }
}
