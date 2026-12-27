//! Plan assisted exit use case.

use crate::board::ports::BoardRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use crate::worktree::use_cases::get_worktree_drift::{
    GetWorktreeDriftHandler, GetWorktreeDriftQuery,
};
use domain::{
    AssistedExitPlan, AssistedExitPlanSnapshot, BlockedReason, CardId, ProjectId, ProjectPath,
};

/// Evaluates whether assisted exit can open a pull request.
pub struct PlanAssistedExitQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
}

/// Assisted exit readiness plan without side effects.
pub struct PlanAssistedExitOutput {
    /// Plan.
    pub plan: AssistedExitPlan,
    /// What the pull request is called when the person names nothing: the title of the card.
    pub title: String,
}

/// `PlanAssistedExitHandler` application handler.
pub struct PlanAssistedExitHandler<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> PlanAssistedExitHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        boards: &'a dyn BoardRepository,
        specs: &'a dyn CardWorktreeSpecRepository,
        git_sync: &'a dyn CardWorktreeGitSync,
    ) -> Self {
        Self { projects, boards, specs, git_sync }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: PlanAssistedExitQuery,
    ) -> Result<PlanAssistedExitOutput, PortError> {
        let project_id = ProjectId::new(query.project_id.clone()).map_err(PortError::rejected)?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let card_id = CardId::new(query.card_id.clone()).map_err(PortError::rejected)?;
        let spec = self
            .specs
            .find_by_card(&project_id, &card_id)
            .await?
            .ok_or_else(|| PortError::missing("worktree.plan_not_found", ""))?;
        let mut blockers = Vec::new();
        if !spec.materialized() {
            blockers.push(BlockedReason::NotMaterialized);
        }
        let drift_handler = GetWorktreeDriftHandler::new(self.projects, self.specs, self.git_sync);
        let drift_out = drift_handler
            .handle(GetWorktreeDriftQuery { project_id: query.project_id, card_id: query.card_id })
            .await?;
        let drift = drift_out.drift;
        let clean = drift.dirty_files().is_empty();
        if !clean {
            blockers.push(BlockedReason::DirtyWorkingTree { files: drift.dirty_files().to_vec() });
        }
        if drift.is_behind() {
            blockers.push(BlockedReason::DriftBehind { behind_count: drift.behind_count() });
        }
        if drift.has_conflicts() {
            blockers.push(BlockedReason::HasConflicts);
        }
        let root = ProjectPath::new(project.path().as_str()).map_err(PortError::rejected)?;
        let pushed = if spec.materialized() {
            self.git_sync
                .is_branch_pushed(&root, spec.base_remote(), spec.branch_name().as_str())
                .await
                .unwrap_or(false)
        } else {
            false
        };
        if spec.materialized() && !pushed {
            blockers.push(BlockedReason::NotPushed);
        }
        let board = self.boards.load(&project_id).await?;
        let title = board
            .card(&card_id)
            .ok_or_else(|| PortError::missing("card.not_found", ""))?
            .title()
            .to_owned();
        let gh_preview = format!(
            "gh pr create --base {} --head {} --title \"{}\"",
            spec.base_branch().as_str(),
            spec.branch_name().as_str(),
            title.replace('"', "\\\"")
        );
        let ready = blockers.is_empty();
        let _ = root;
        let plan = AssistedExitPlanSnapshot {
            ready,
            target_base_branch: spec.base_branch().as_str().to_owned(),
            feature_branch: spec.branch_name().as_str().to_owned(),
            pr_url: None,
            gh_command_preview: Some(gh_preview),
            blockers,
            clean_working_tree: clean,
            drift_behind: drift.behind_count(),
        }
        .into_plan();
        Ok(PlanAssistedExitOutput { plan, title })
    }
}
