//! [`CreateAgentProfileHandler`].

use crate::agent_profile::parse_agent_profile_fields::AgentProfileFieldInput;
use crate::agent_profile::ports::AgentProfileRepository;
use crate::shared::ports::PortError;
use orch_domain::AgentProfile;

/// Creates a custom global agent profile.
pub struct CreateAgentProfileQuery {
    /// Validated field tokens.
    pub fields: AgentProfileFieldInput,
}

/// Saved profile.
pub struct CreateAgentProfileOutput {
    /// `item` field.
    pub item: AgentProfile,
}

/// Persists a new custom global profile.
pub struct CreateAgentProfileHandler<'a> {
    repo: &'a dyn AgentProfileRepository,
}

impl<'a> CreateAgentProfileHandler<'a> {
    /// Returns `new`.
    pub const fn new(repo: &'a dyn AgentProfileRepository) -> Self {
        Self { repo }
    }

    /// Executes the use case.
    pub async fn handle(
        &self,
        query: CreateAgentProfileQuery,
    ) -> Result<CreateAgentProfileOutput, PortError> {
        let slug_token = query.fields.slug.clone();
        let profile = query.fields.to_profile(None)?;
        if profile.is_builtin() {
            return Err(PortError::invalid("agent_profile.builtin_is_fixed", ""));
        }
        if self.repo.find_by_slug(profile.slug()).await?.is_some() {
            return Err(PortError::invalid("agent_profile.id_taken", slug_token.clone()));
        }
        self.repo.save(&profile).await?;
        Ok(CreateAgentProfileOutput { item: profile })
    }
}
