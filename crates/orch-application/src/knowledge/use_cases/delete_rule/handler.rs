//! [`DeleteRuleHandler`].

use super::query::DeleteRuleQuery;
use crate::knowledge::ports::ProjectRuleRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RuleId};

/// Deletes a rule.
pub struct DeleteRuleHandler<'a> {
    repo: &'a dyn ProjectRuleRepository,
}
impl<'a> DeleteRuleHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn ProjectRuleRepository) -> Self {
        Self { repo }
    }
    /// Removes the rule from the repository.
    pub async fn handle(&self, query: DeleteRuleQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = RuleId::new(query.rule_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &id).await
    }
}
