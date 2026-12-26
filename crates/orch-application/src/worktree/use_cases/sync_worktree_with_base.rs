//! Sync worktree with base use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use orch_domain::{CardId, ProjectId, ProjectPath, SyncWorktreeOutcome};

/// Rebases or merges a card branch onto its integration base.
pub struct SyncWorktreeWithBaseQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// `rebase` or `merge`.
    pub mode: String,
}

/// Result of syncing a worktree with its base branch.
pub struct SyncWorktreeWithBaseOutput {
    /// Outcome.
    pub outcome: SyncWorktreeOutcome,
}

/// `SyncWorktreeWithBaseHandler` application handler.
pub struct SyncWorktreeWithBaseHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> SyncWorktreeWithBaseHandler<'a> {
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
        query: SyncWorktreeWithBaseQuery,
    ) -> Result<SyncWorktreeWithBaseOutput, PortError> {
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
        if !spec.materialized() {
            return Ok(SyncWorktreeWithBaseOutput {
                outcome: SyncWorktreeOutcome::Blocked {
                    reason: "worktree not materialized".into(),
                },
            });
        }
        let root = ProjectPath::new(project.path().as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let worktree_abs = std::path::Path::new(project.path().as_str())
            .join(spec.worktree_path())
            .to_string_lossy()
            .into_owned();
        let dirty = self.git_sync.list_dirty_files(&worktree_abs).await?;
        if !dirty.is_empty() {
            return Ok(SyncWorktreeWithBaseOutput {
                outcome: SyncWorktreeOutcome::Blocked { reason: "dirty working tree".into() },
            });
        }
        let remote = spec.base_remote();
        let branch = spec.base_branch().as_str();
        let _ = self.git_sync.try_fetch_remote_branch(&root, remote, branch).await;
        let latest_sha = self.git_sync.resolve_ref_sha(&root, remote, branch, true).await?;
        let mode = query.mode.as_str();
        let result = if mode == "merge" {
            self.git_sync.merge_base_into_head(&worktree_abs, &latest_sha).await
        } else {
            self.git_sync
                .rebase_onto(
                    &worktree_abs,
                    &latest_sha,
                    spec.base_sha(),
                    spec.branch_name().as_str(),
                )
                .await
        };
        match result {
            Ok(()) => {
                spec.set_base_sha(latest_sha);
                self.specs.save(&project_id, &spec).await?;
                Ok(SyncWorktreeWithBaseOutput { outcome: SyncWorktreeOutcome::Synced })
            }
            Err(err) => {
                let dirty_after =
                    self.git_sync.list_dirty_files(&worktree_abs).await.unwrap_or_default();
                let _ = self.git_sync.abort_rebase_if_needed(&worktree_abs).await;
                if dirty_after.is_empty() {
                    Ok(SyncWorktreeWithBaseOutput {
                        outcome: SyncWorktreeOutcome::Blocked { reason: err.to_string() },
                    })
                } else {
                    Ok(SyncWorktreeWithBaseOutput {
                        outcome: SyncWorktreeOutcome::Conflicts { files: dirty_after },
                    })
                }
            }
        }
    }
}
