//! Get rule use case.

use crate::knowledge::ports::ProjectRuleRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, ProjectRule, RuleId};

/// Loads a rule by id.
pub struct GetRuleQuery {
    /// Registered project id.
    pub project_id: String,
    /// Rule id slug.
    pub rule_id: String,
}

/// Loaded rule.
/// Result payload.
pub struct GetRuleOutput {
    /// Requested rule.
    pub item: ProjectRule,
}

/// Loads one rule.
pub struct GetRuleHandler<'a> {
    repo: &'a dyn ProjectRuleRepository,
}
impl<'a> GetRuleHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn ProjectRuleRepository) -> Self {
        Self { repo }
    }
    /// Returns the rule aggregate by id.
    pub async fn handle(&self, query: GetRuleQuery) -> Result<GetRuleOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = RuleId::new(query.rule_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let item = self
            .repo
            .find_by_id(&project_id, &id)
            .await?
            .ok_or_else(|| PortError::Validation("rule not found".into()))?;
        Ok(GetRuleOutput { item })
    }
}
