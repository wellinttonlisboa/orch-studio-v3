//! [`DeleteAgentProfileHandler`].

use super::query::DeleteAgentProfileQuery;
use crate::agent_profile::ports::AgentProfileRepository;
use crate::shared::ports::PortError;
use orch_domain::AgentProfileSlug;

/// `DeleteAgentProfileHandler`.
pub struct DeleteAgentProfileHandler<'a> {
    repo: &'a dyn AgentProfileRepository,
}

impl<'a> DeleteAgentProfileHandler<'a> {
    /// Returns `new`.
    pub const fn new(repo: &'a dyn AgentProfileRepository) -> Self {
        Self { repo }
    }

    /// Executes the use case.
    pub async fn handle(&self, query: DeleteAgentProfileQuery) -> Result<(), PortError> {
        let slug =
            AgentProfileSlug::new(query.slug).map_err(|e| PortError::Validation(e.to_string()))?;
        let existing = self
            .repo
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::NotFound("agent profile not found".into()))?;
        if existing.is_builtin() {
            return Err(PortError::Validation("cannot delete builtin profile".into()));
        }
        self.repo.delete(&slug).await
    }
}
