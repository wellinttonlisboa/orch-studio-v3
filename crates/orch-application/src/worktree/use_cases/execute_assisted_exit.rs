//! Execute assisted exit use case.

use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use crate::worktree::ports::{CardWorktreeGitSync, CardWorktreeSpecRepository};
use crate::worktree::use_cases::plan_assisted_exit::{
    PlanAssistedExitHandler, PlanAssistedExitQuery,
};
use orch_domain::{AssistedExitPlan, CardId, ProjectId, ProjectPath};

/// Opens or prepares a pull request for assisted exit.
pub struct ExecuteAssistedExitQuery {
    /// Project identifier.
    pub project_id: String,
    /// Board card identifier.
    pub card_id: String,
    /// Optional pull request title.
    pub title: Option<String>,
}

/// Assisted exit result including PR URL or blockers.
pub struct ExecuteAssistedExitOutput {
    /// Plan.
    pub plan: AssistedExitPlan,
}

/// `ExecuteAssistedExitHandler` application handler.
pub struct ExecuteAssistedExitHandler<'a> {
    projects: &'a dyn ProjectRepository,
    specs: &'a dyn CardWorktreeSpecRepository,
    git_sync: &'a dyn CardWorktreeGitSync,
}

impl<'a> ExecuteAssistedExitHandler<'a> {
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
        query: ExecuteAssistedExitQuery,
    ) -> Result<ExecuteAssistedExitOutput, PortError> {
        let planner = PlanAssistedExitHandler::new(self.projects, self.specs, self.git_sync);
        let plan_out = planner
            .handle(PlanAssistedExitQuery {
                project_id: query.project_id.clone(),
                card_id: query.card_id.clone(),
            })
            .await?;
        if !plan_out.plan.ready() {
            return Ok(ExecuteAssistedExitOutput { plan: plan_out.plan });
        }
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
        let title = query.title.unwrap_or_else(|| "Orch assisted exit".to_owned());
        let (pr_url, gh_preview) = self
            .git_sync
            .try_create_pull_request(
                &root,
                &title,
                spec.branch_name().as_str(),
                spec.base_branch().as_str(),
            )
            .await?;
        let plan = orch_domain::AssistedExitPlanSnapshot {
            ready: pr_url.is_some(),
            target_base_branch: spec.base_branch().as_str().to_owned(),
            feature_branch: spec.branch_name().as_str().to_owned(),
            pr_url,
            gh_command_preview: gh_preview,
            blockers: vec![],
            clean_working_tree: true,
            drift_behind: 0,
        }
        .into_plan();
        Ok(ExecuteAssistedExitOutput { plan })
    }
}
