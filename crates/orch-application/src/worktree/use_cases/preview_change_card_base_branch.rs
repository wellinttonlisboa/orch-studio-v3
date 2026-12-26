//! Preview change card base branch use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use orch_domain::{CardId, GitBranchName, PreviewBaseBranchChange, ProjectId, ProjectPath};

/// Preview impact of changing a card integration base branch.
pub struct PreviewChangeCardBaseBranchQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Target integration branch name.
    pub new_base_branch: String,
}

/// Non-mutating preview of a base-branch change.
pub struct PreviewChangeCardBaseBranchOutput {
    /// Preview.
    pub preview: PreviewBaseBranchChange,
}

/// `PreviewChangeCardBaseBranchHandler` application handler.
pub struct PreviewChangeCardBaseBranchHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> PreviewChangeCardBaseBranchHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
        git_sync: &'a dyn CardWorktreeGitSync,
    ) -> Self {
        Self { projects, specs, git_sync }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: PreviewChangeCardBaseBranchQuery,
    ) -> Result<PreviewChangeCardBaseBranchOutput, PortError> {
        GitBranchName::new(&query.new_base_branch)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".into()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::Validation("worktree spec not found".into()))?;
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let commits = if spec.materialized() {
            self.git_sync
                .list_commits_between(&root, spec.base_sha(), spec.branch_name().as_str())
                .await
                .unwrap_or_default()
        } else {
            vec![]
        };
        let preview = PreviewBaseBranchChange::new(
            spec.base_branch().as_str(),
            &query.new_base_branch,
            commits,
            true,
        );
        Ok(PreviewChangeCardBaseBranchOutput { preview })
    }
}
