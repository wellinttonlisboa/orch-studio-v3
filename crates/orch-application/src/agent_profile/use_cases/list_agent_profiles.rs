//! List global agent profiles.

use crate::agent_profile::ports::AgentProfileRepository;
use crate::shared::ports::PortError;
use orch_domain::{AgentProfile, builtin_agent_profiles};

/// Lists global agent profiles (seeds builtins when empty).
pub struct ListAgentProfilesQuery;

/// Global agent profile list.
pub struct ListAgentProfilesOutput {
    /// Profiles sorted by slug.
    pub items: Vec<AgentProfile>,
}

/// Lists global profiles and seeds builtins on first empty catalog.
pub struct ListAgentProfilesHandler<'a> {
    repo: &'a dyn AgentProfileRepository,
}

impl<'a> ListAgentProfilesHandler<'a> {
    /// Creates the handler.
    pub const fn new(repo: &'a dyn AgentProfileRepository) -> Self {
        Self { repo }
    }

    /// Returns global profiles sorted by slug.
    pub async fn handle(
        &self,
        _query: ListAgentProfilesQuery,
    ) -> Result<ListAgentProfilesOutput, PortError> {
        let mut items = self.repo.list().await?;
        if items.is_empty() {
            let seeds = builtin_agent_profiles()
                .map_err(|e| PortError::Repository(format!("builtin profiles: {e}")))?;
            for profile in &seeds {
                self.repo.save(profile).await?;
            }
            items = seeds;
        }
        items.sort_by(|a, b| a.slug().as_str().cmp(b.slug().as_str()));
        Ok(ListAgentProfilesOutput { items })
    }
}
