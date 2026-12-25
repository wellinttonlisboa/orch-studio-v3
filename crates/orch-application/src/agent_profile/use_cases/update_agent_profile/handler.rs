//! [`UpdateAgentProfileHandler`].

use super::output::UpdateAgentProfileOutput;
use super::query::UpdateAgentProfileQuery;
use crate::agent_profile::ports::AgentProfileRepository;
use crate::shared::ports::PortError;
use orch_domain::AgentProfileSlug;

/// `UpdateAgentProfileHandler`.
pub struct UpdateAgentProfileHandler<'a> {
    repo: &'a dyn AgentProfileRepository,
}

impl<'a> UpdateAgentProfileHandler<'a> {
    /// Returns `new`.
    pub const fn new(repo: &'a dyn AgentProfileRepository) -> Self {
        Self { repo }
    }

    /// Executes the use case.
    pub async fn handle(
        &self,
        query: UpdateAgentProfileQuery,
    ) -> Result<UpdateAgentProfileOutput, PortError> {
        let slug = AgentProfileSlug::new(query.fields.slug.clone())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let existing = self
            .repo
            .find_by_slug(&slug)
            .await?
            .ok_or_else(|| PortError::NotFound("agent profile not found".into()))?;
        let profile = query.fields.to_profile(Some(&existing))?;
        self.repo.save(&profile).await?;
        Ok(UpdateAgentProfileOutput { item: profile })
    }
}
