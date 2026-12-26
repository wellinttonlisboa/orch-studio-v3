//! Update rule use case.

use crate::knowledge::ports::ProjectRuleRepository;
use crate::shared::ports::{Clock, PortError};
use orch_domain::{ProjectId, RuleId};

/// Updates rule definition fields.
pub struct UpdateRuleQuery {
    /// Registered project id.
    pub project_id: String,
    /// Rule id slug.
    pub rule_id: String,
    /// Rule name.
    pub name: String,
    /// Rule description.
    pub description: String,
    /// Rule severity token.
    pub severity: String,
    /// Rule scope token.
    pub scope: String,
    /// Rule match pattern.
    pub pattern: String,
}

/// Updates a rule.
pub struct UpdateRuleHandler<'a> {
    repo: &'a dyn ProjectRuleRepository,
    clock: &'a dyn Clock,
}
impl<'a> UpdateRuleHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn ProjectRuleRepository, clock: &'a dyn Clock) -> Self {
        Self { repo, clock }
    }
    /// Applies rule field changes.
    pub async fn handle(&self, query: UpdateRuleQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = RuleId::new(query.rule_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("rule not found".into()))?;
        let now = crate::shared::ports::domain_unix_ms(self.clock)?;
        let severity = orch_domain::RuleSeverity::from_str_token(&query.severity)
            .ok_or_else(|| PortError::Validation("invalid severity".into()))?;
        let scope = orch_domain::RuleScope::from_str_token(&query.scope)
            .ok_or_else(|| PortError::Validation("invalid scope".into()))?;
        item.update(query.name, query.description, severity, scope, query.pattern, now)
            .map_err(|e| PortError::Validation(e.to_string()))?;

        self.repo.save(&project_id, &item).await
    }
}
