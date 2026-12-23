//! [`ProjectRuleRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{ProjectId, ProjectRule, RuleId};

use crate::shared::ports::PortError;

#[async_trait]
pub trait ProjectRuleRepository: Send + Sync {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectRule>, PortError>;
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &RuleId,
    ) -> Result<Option<ProjectRule>, PortError>;
    async fn save(&self, project_id: &ProjectId, item: &ProjectRule) -> Result<(), PortError>;
    async fn delete(&self, project_id: &ProjectId, id: &RuleId) -> Result<(), PortError>;
}
