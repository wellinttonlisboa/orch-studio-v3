//! [`ProvisionCardWorktreeHandler`] — spec and, when the setting is on, the folder of a new card.

use crate::shared::ports::PortError;
use crate::worktree::provision_card_worktree_deps::ProvisionCardWorktreeDeps;
use crate::worktree::use_cases::ensure_card_worktree_spec::{
    EnsureCardWorktreeSpecHandler, EnsureCardWorktreeSpecQuery,
};
use crate::worktree::use_cases::materialize_card_worktree::{
    MaterializeCardWorktreeHandler, MaterializeCardWorktreeQuery,
};
use domain::{ActivityEventKind, CardWorktreeSpec, ProjectId, ProjectPath};

/// Card that just appeared, or one that is opened without a folder.
pub struct ProvisionCardWorktreeQuery {
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: String,
    /// Optional base branch.
    pub base_branch_override: Option<String>,
    /// Why the base was overridden.
    pub override_reason: Option<String>,
    /// When true, materialize even if **Worktree on create** is off. Used on open.
    pub force_materialize: bool,
}

/// Spec after provision.
pub struct ProvisionCardWorktreeOutput {
    /// Spec.
    pub spec: CardWorktreeSpec,
}

/// Ensures the spec of a card and creates the worktree when asked.
pub struct ProvisionCardWorktreeHandler<'a> {
    deps: ProvisionCardWorktreeDeps<'a>,
}

impl<'a> ProvisionCardWorktreeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(deps: ProvisionCardWorktreeDeps<'a>) -> Self {
        Self { deps }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ProvisionCardWorktreeQuery,
    ) -> Result<ProvisionCardWorktreeOutput, PortError> {
        let ensured = EnsureCardWorktreeSpecHandler::new(
            self.deps.projects,
            self.deps.boards,
            self.deps.config,
            self.deps.specs,
            self.deps.git_inspector,
        )
        .handle(EnsureCardWorktreeSpecQuery {
            project_id: query.project_id.clone(),
            card_id: query.card_id.clone(),
            base_branch_override: query.base_branch_override,
            override_reason: query.override_reason,
        })
        .await?;
        let project_id = ProjectId::new(query.project_id.clone()).map_err(PortError::rejected)?;
        let project = self
            .deps
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let path = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let settings = self.deps.settings.load(&path).await?;
        let should_make = query.force_materialize || settings.on_create.is_on();
        if !should_make {
            return Ok(ProvisionCardWorktreeOutput { spec: ensured.spec });
        }
        if self.deps.git.head_commit(project.path().as_str()).await.is_err() {
            return Ok(ProvisionCardWorktreeOutput { spec: ensured.spec });
        }
        let made = MaterializeCardWorktreeHandler::new(
            self.deps.projects,
            self.deps.specs,
            self.deps.worktrees,
            self.deps.git,
            self.deps.git_sync,
        )
        .handle(MaterializeCardWorktreeQuery {
            project_id: query.project_id,
            card_id: query.card_id.clone(),
        })
        .await?;
        if settings.copy_on_write.is_on() {
            let folder =
                std::path::Path::new(project.path().as_str()).join(made.spec.worktree_path());
            let _ = self
                .deps
                .clone
                .clone_heavy_dirs(project.path().as_str(), &folder.to_string_lossy())
                .await;
        }
        let _ = self.deps.activity.tell(ActivityEventKind::WorktreeChanged).await;
        Ok(ProvisionCardWorktreeOutput { spec: made.spec })
    }
}
