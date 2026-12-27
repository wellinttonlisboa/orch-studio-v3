//! [`DeleteAgentProfileHandler`].

use crate::agent_profile::ports::AgentProfileRepository;
use crate::shared::ports::PortError;
use orch_domain::AgentProfileSlug;

/// `DeleteAgentProfileQuery`.
pub struct DeleteAgentProfileQuery {
    /// `slug` field.
    pub slug: String,
}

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
        let slug = AgentProfileSlug::new(query.slug).map_err(PortError::rejected)?;
        let existing = self
            .repo
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::missing("agent_profile.not_found", ""))?;
        if existing.is_builtin() {
            return Err(PortError::invalid("agent_profile.builtin_is_fixed", ""));
        }
        self.repo.delete(&slug).await
    }
}
