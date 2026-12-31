//! [`CardSituationReader`].

use domain::ProjectId;

use super::project_card_situations::ProjectCardSituations;
use crate::agent_run::ports::{AgentRunHistory, AgentRunRegistry};
use crate::board::ports::{
    CardArtifactStore, CardReviewReportStore, CardRolloutStore, SpecChecksStore,
};
use crate::flow::ports::{AgentQuestionRepository, ApprovalRepository};
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// Reads what is going on around the cards of a project.
#[derive(Clone, Copy)]
pub struct CardSituationReader<'a> {
    /// Documents of the cards.
    pub artifacts: &'a dyn CardArtifactStore,
    /// Review evidence.
    pub reports: &'a dyn CardReviewReportStore,
    /// What the checks found.
    pub checks: &'a dyn SpecChecksStore,
    /// Homologation and production records.
    pub rollouts: &'a dyn CardRolloutStore,
    /// Agent runs of now.
    pub runs: &'a dyn AgentRunRegistry,
    /// Agent runs from before the app opened.
    pub history: &'a dyn AgentRunHistory,
    /// Flow approvals.
    pub approvals: &'a dyn ApprovalRepository,
    /// Questions agents asked.
    pub questions: &'a dyn AgentQuestionRepository,
    /// Branch of each card worktree.
    pub specs: &'a dyn CardWorktreeSpecRepository,
    /// Server of the project.
    pub host: ProjectHost<'a>,
    /// Merge requests of that server.
    pub merge_requests: &'a dyn MergeRequestHost,
}

impl<'a> CardSituationReader<'a> {
    /// Loads what the cards of a project share, once for all of them.
    pub async fn of_project(
        self,
        project_id: &ProjectId,
    ) -> Result<ProjectCardSituations<'a>, PortError> {
        let mut runs = self.runs.list_for_project(project_id).await?;
        for past in self.history.last_of_cards(project_id).await? {
            if runs.iter().all(|run| run.id() != past.snapshot.id()) {
                runs.push(past.snapshot);
            }
        }
        runs.sort_by_key(|run| std::cmp::Reverse(run.started_at_unix_ms()));
        Ok(ProjectCardSituations {
            project_id: project_id.clone(),
            approvals: self.approvals.list(project_id).await?,
            questions: self.questions.list(project_id).await?,
            runs,
            reader: self,
        })
    }
}
