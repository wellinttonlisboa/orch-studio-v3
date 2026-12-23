use super::query::DeleteRuleQuery;
use crate::knowledge::ports::ProjectRuleRepository;
use crate::shared::ports::PortError;
use orch_domain::{ProjectId, RuleId};

pub struct DeleteRuleHandler<'a> {
    repo: &'a dyn ProjectRuleRepository,
}
impl<'a> DeleteRuleHandler<'a> {
    pub const fn new(repo: &'a dyn ProjectRuleRepository) -> Self {
        Self { repo }
    }
    pub async fn handle(&self, query: DeleteRuleQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let id = RuleId::new(query.rule_id).map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.delete(&project_id, &id).await
    }
}
