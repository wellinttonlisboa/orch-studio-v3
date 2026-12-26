//! Materialize card worktree use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{
    CardWorktreeGit, CardWorktreeGitSync, CardWorktreeSpecRepository, WorktreeMetadataRepository,
};
use orch_domain::{CardId, CardWorktree, CardWorktreeSpec, ProjectId, ProjectPath};

/// Creates the on-disk git worktree for a card.
pub struct MaterializeCardWorktreeQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}

/// Materialized worktree spec after creation.
pub struct MaterializeCardWorktreeOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

/// `MaterializeCardWorktreeHandler` application handler.
pub struct MaterializeCardWorktreeHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    worktrees: &'a dyn WorktreeMetadataRepository,
    git: &'a dyn CardWorktreeGit,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> MaterializeCardWorktreeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
        worktrees: &'a dyn WorktreeMetadataRepository,
        git: &'a dyn CardWorktreeGit,
        git_sync: &'a dyn CardWorktreeGitSync,
    ) -> Self {
        Self { projects, specs, worktrees, git, git_sync }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: MaterializeCardWorktreeQuery,
    ) -> Result<MaterializeCardWorktreeOutput, PortError> {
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
        if spec.materialized() {
            return Ok(MaterializeCardWorktreeOutput { spec });
        }
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let remote = spec.base_remote();
        let branch = spec.base_branch().as_str();
        let fetched = self.git_sync.try_fetch_remote_branch(&root, remote, branch).await?;
        let offline_fallback = !fetched;
        let base_sha =
            self.git_sync.resolve_ref_sha(&root, remote, branch, offline_fallback).await?;
        let start_point =
            if offline_fallback { branch.to_owned() } else { format!("{remote}/{branch}") };
        let head = self
            .git_sync
            .add_worktree_from_ref(
                &root,
                spec.worktree_path(),
                spec.branch_name().as_str(),
                &start_point,
            )
            .await?;
        spec.set_base_sha(&base_sha);
        spec.mark_materialized(&base_sha, &head);
        self.specs.save(&project_id, &spec).await?;
        let absolute = std::path::Path::new(project.path().as_str())
            .join(spec.worktree_path())
            .to_string_lossy()
            .into_owned();
        let dirty = self.git.is_dirty(&absolute).await?;
        let worktree = CardWorktree::new(
            card_id.clone(),
            spec.branch_name().as_str(),
            spec.worktree_path(),
            head,
            dirty,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.worktrees.save(&project_id, &worktree).await?;
        Ok(MaterializeCardWorktreeOutput { spec })
    }
}
