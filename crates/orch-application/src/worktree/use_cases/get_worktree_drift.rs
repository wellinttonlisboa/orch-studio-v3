//! Get worktree drift use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use orch_domain::{CardId, ProjectId, ProjectPath, WorktreeDriftSnapshot, WorktreeDriftStatus};

/// Computes drift between a card branch and its integration base.
pub struct GetWorktreeDriftQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}

/// Drift snapshot for a card worktree.
pub struct GetWorktreeDriftOutput {
    /// Drift.
    pub drift: WorktreeDriftStatus,
}

/// `GetWorktreeDriftHandler` application handler.
pub struct GetWorktreeDriftHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> GetWorktreeDriftHandler<'a> {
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
        query: GetWorktreeDriftQuery,
    ) -> Result<GetWorktreeDriftOutput, PortError> {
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
        if !spec.materialized() {
            let drift = WorktreeDriftSnapshot {
                behind_count: 0,
                ahead_count: 0,
                base_branch: spec.base_branch().as_str().to_owned(),
                base_sha: spec.base_sha().to_owned(),
                latest_base_sha: spec.base_sha().to_owned(),
                dirty_files: vec![],
                has_conflicts: false,
                offline_fallback: false,
            }
            .into_status();
            return Ok(GetWorktreeDriftOutput { drift });
        }
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let remote = spec.base_remote();
        let branch = spec.base_branch().as_str();
        let fetched = self.git_sync.try_fetch_remote_branch(&root, remote, branch).await?;
        let latest_sha = self.git_sync.resolve_ref_sha(&root, remote, branch, !fetched).await?;
        let worktree_abs = std::path::Path::new(project.path().as_str())
            .join(spec.worktree_path())
            .to_string_lossy()
            .into_owned();
        let (ahead, behind) = self
            .git_sync
            .rev_list_ahead_behind(&root, spec.branch_name().as_str(), &latest_sha)
            .await?;
        let dirty_files = self.git_sync.list_dirty_files(&worktree_abs).await?;
        let drift = WorktreeDriftSnapshot {
            behind_count: behind,
            ahead_count: ahead,
            base_branch: branch.to_owned(),
            base_sha: spec.base_sha().to_owned(),
            latest_base_sha: latest_sha,
            dirty_files,
            has_conflicts: false,
            offline_fallback: !fetched,
        }
        .into_status();
        Ok(GetWorktreeDriftOutput { drift })
    }
}
