//! Change card base branch use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use orch_domain::{CardId, CardWorktreeSpec, GitBranchName, ProjectId, ProjectPath};

/// Applies a new integration base branch to a card worktree spec.
pub struct ChangeCardBaseBranchQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Target integration branch name.
    pub new_base_branch: String,
    /// Optional reason for a base-branch override.
    pub override_reason: Option<String>,
}

/// Updated worktree spec after a base-branch change.
pub struct ChangeCardBaseBranchOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

/// `ChangeCardBaseBranchHandler` application handler.
pub struct ChangeCardBaseBranchHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> ChangeCardBaseBranchHandler<'a> {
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
        query: ChangeCardBaseBranchQuery,
    ) -> Result<ChangeCardBaseBranchOutput, PortError> {
        let new_base = GitBranchName::new(query.new_base_branch)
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
        let mut spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::Validation("worktree spec not found".into()))?;
        let old_base_sha = spec.base_sha().to_owned();
        if spec.materialized() {
            let root = ProjectPath::new(project.path().as_str())
                .map_err(|e| PortError::Validation(e.to_string()))?;
            let remote = spec.base_remote();
            let _ = self.git_sync.try_fetch_remote_branch(&root, remote, new_base.as_str()).await;
            let new_sha =
                self.git_sync.resolve_ref_sha(&root, remote, new_base.as_str(), true).await?;
            let worktree_abs = std::path::Path::new(project.path().as_str())
                .join(spec.worktree_path())
                .to_string_lossy()
                .into_owned();
            if let Err(err) = self
                .git_sync
                .rebase_onto(&worktree_abs, &new_sha, &old_base_sha, spec.branch_name().as_str())
                .await
            {
                let _ = self.git_sync.abort_rebase_if_needed(&worktree_abs).await;
                return Err(err);
            }
            spec.set_base_sha(new_sha);
        }
        spec.set_base_branch(new_base, false, query.override_reason);
        self.specs.save(&project_id, &spec).await?;
        Ok(ChangeCardBaseBranchOutput { spec })
    }
}
