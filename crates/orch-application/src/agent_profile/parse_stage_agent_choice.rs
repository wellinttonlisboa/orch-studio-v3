//! Reads the pick of a stage from its tokens.

use orch_domain::{AgentKindSlug, AgentProfileSlug, StageAgentChoice};

use crate::shared::ports::PortError;

/// Empty tokens mean nothing was picked.
pub(super) fn parse_stage_agent_choice(
    profile_slug: Option<String>,
    provider_slug: Option<String>,
) -> Result<StageAgentChoice, PortError> {
    let profile = filled(profile_slug).map(AgentProfileSlug::new).transpose();
    Ok(StageAgentChoice {
        profile: profile.map_err(|e| PortError::Validation(e.to_string()))?,
        provider: parse_provider(provider_slug)?,
    })
}

/// Reads an optional CLI slug.
pub(super) fn parse_provider(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    let provider = filled(raw).map(AgentKindSlug::new).transpose();
    provider.map_err(|e| PortError::Validation(e.to_string()))
}

fn filled(raw: Option<String>) -> Option<String> {
    raw.filter(|value| !value.trim().is_empty())
}
