#![allow(missing_docs)]
//! [`EnsureCardWorktreeSpecHandler`].

use orch_domain::{
    CardId, CardWorktreeSpec, GitBranchName, ProjectId, ProjectPath, format_card_branch_name,
    resolve_card_base_branch,
};

use super::output::EnsureCardWorktreeSpecOutput;
use super::query::EnsureCardWorktreeSpecQuery;
use crate::board::ports::BoardRepository;
use crate::project::ports::{OrchProjectConfigReader, ProjectRepository};
use crate::shared::ports::PortError;
use crate::worktree::ports::CardWorktreeSpecRepository;

/// `EnsureCardWorktreeSpecHandler` application handler.
pub struct EnsureCardWorktreeSpecHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    config: &'a dyn OrchProjectConfigReader,
    specs: &'a dyn CardWorktreeSpecRepository,
}

impl<'a> EnsureCardWorktreeSpecHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        config: &'a dyn OrchProjectConfigReader,
        specs: &'a dyn CardWorktreeSpecRepository,
    ) -> Self {
        Self { projects, boards, config, specs }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: EnsureCardWorktreeSpecQuery,
    ) -> Result<EnsureCardWorktreeSpecOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card =
            board.card(&card_id).ok_or_else(|| PortError::Validation("card not found".into()))?;
        if self.specs.find_by_card(&project_id, &card_id).await?.is_some() {
            let existing = self
                .specs
                .find_by_card(&project_id, &card_id)
                .await?
                .ok_or_else(|| PortError::Repository("spec disappeared".into()))?;
            return Ok(EnsureCardWorktreeSpecOutput { spec: existing });
        }
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let snapshot = self.config.read(&root).await?;
        let policy = snapshot
            .git_policy()
            .ok_or_else(|| PortError::Validation("project git policy is not configured".into()))?;
        let explicit = match query.base_branch_override {
            Some(branch) => {
                Some(GitBranchName::new(branch).map_err(|e| PortError::Validation(e.to_string()))?)
            }
            None => None,
        };
        let (base_branch, from_policy) =
            resolve_card_base_branch(policy, card.card_type(), explicit.as_ref())
                .map_err(|e| PortError::Validation(e.to_string()))?;
        let branch_name =
            format_card_branch_name(policy, card.card_type(), card.id(), card.title())
                .map_err(|e| PortError::Validation(e.to_string()))?;
        let worktree_path = format!(".orch-v3/worktrees/{}", card_id.as_str());
        let spec = CardWorktreeSpec::lazy(
            card_id,
            policy.default_remote(),
            base_branch,
            branch_name,
            worktree_path,
            from_policy,
            query.override_reason,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.specs.save(&project_id, &spec).await?;
        Ok(EnsureCardWorktreeSpecOutput { spec })
    }
}
