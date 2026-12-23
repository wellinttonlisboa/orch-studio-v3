//! [`CreateRuleHandler`].

use super::output::CreateRuleOutput;
use super::query::CreateRuleQuery;
use crate::knowledge::ports::ProjectRuleRepository;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{ProjectId, ProjectRule, RuleId};

/// Creates a project rule.
pub struct CreateRuleHandler<'a> {
    projects: &'a dyn ProjectRepository,
    repo: &'a dyn ProjectRuleRepository,
    clock: &'a dyn Clock,
}
impl<'a> CreateRuleHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        repo: &'a dyn ProjectRuleRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, repo, clock }
    }
    /// Persists a new lint-style rule.
    pub async fn handle(&self, query: CreateRuleQuery) -> Result<CreateRuleOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        if self.projects.find_by_id(&project_id).await?.is_none() {
            return Err(PortError::Validation("project not found".into()));
        }
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        let id =
            RuleId::new(format!("rule-{now}")).map_err(|e| PortError::Validation(e.to_string()))?;
        let severity = orch_domain::RuleSeverity::from_str_token(&query.severity)
            .ok_or_else(|| PortError::Validation("invalid severity".into()))?;
        let scope = orch_domain::RuleScope::from_str_token(&query.scope)
            .ok_or_else(|| PortError::Validation("invalid scope".into()))?;
        let item = ProjectRule::new(
            id,
            query.name,
            query.description,
            severity,
            scope,
            query.pattern,
            now,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&project_id, &item).await?;
        Ok(CreateRuleOutput { item })
    }
}
