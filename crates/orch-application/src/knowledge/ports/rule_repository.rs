//! [`ProjectRuleRepository`] outbound port.

use async_trait::async_trait;
use orch_domain::{ProjectId, ProjectRule, RuleId};

use crate::shared::ports::PortError;

/// Persists lint-style project rules.
#[async_trait]
pub trait ProjectRuleRepository: Send + Sync {
    /// Lists rules for a project.
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ProjectRule>, PortError>;

    /// Finds one rule by id.
    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &RuleId,
    ) -> Result<Option<ProjectRule>, PortError>;

    /// Inserts or updates a rule.
    async fn save(&self, project_id: &ProjectId, item: &ProjectRule) -> Result<(), PortError>;

    /// Deletes a rule when present.
    async fn delete(&self, project_id: &ProjectId, id: &RuleId) -> Result<(), PortError>;
}
