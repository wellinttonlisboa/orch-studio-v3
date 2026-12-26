//! List rules use case.

use crate::knowledge::ports::ProjectRuleRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, ProjectRule};

/// Lists rules for a project.
pub struct ListRulesQuery {
    /// Registered project id.
    pub project_id: String,
}

/// Rules for the project.
/// Result payload.
pub struct ListRulesOutput {
    /// Rule list.
    pub items: Vec<ProjectRule>,
}

/// Lists rules for a project.
pub struct ListRulesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn ProjectRuleRepository,
}

impl<'a> ListRulesHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn ProjectRuleRepository,
    ) -> Self {
        Self { projects, repo }
    }
    /// Returns all rules after validating the project.
    pub async fn handle(&self, query: ListRulesQuery) -> Result<ListRulesOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let items = self.repo.list(&project_id).await?;

        Ok(ListRulesOutput { items })
    }
}
