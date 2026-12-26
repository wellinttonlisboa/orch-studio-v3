//! Agents by stage on the wire.

use orch_application::agent_profile::use_cases::GetStageAgentsOutput;
use orch_domain::{StageAgent, StageAgentError};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Picks of a scope and the agent each stage ends up with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageAgentsDto {
    /// CLI for the profiles that come with the app.
    pub default_provider: Option<String>,
    /// Every stage with work to do, in order.
    pub stages: Vec<StageAgentRowDto>,
}

/// One stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageAgentRowDto {
    /// Stage token.
    pub stage: String,
    /// Profile picked in this scope.
    pub profile_slug: Option<String>,
    /// CLI picked in this scope.
    pub provider_slug: Option<String>,
    /// Agent that works on the stage, if any.
    pub agent: Option<ResolvedStageAgentDto>,
    /// Picked profile that does not exist anymore.
    pub missing_profile: Option<String>,
}

/// Agent that works on a stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ResolvedStageAgentDto {
    /// Profile slug; without one the run only reads.
    pub profile_slug: Option<String>,
    /// Profile name.
    pub profile_name: Option<String>,
    /// CLI that runs it.
    pub provider_slug: String,
    /// `project`, `global`, or `automatic`.
    pub origin: String,
}

/// Replaces the picks of a scope.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SaveStageAgentsBody {
    /// CLI for the profiles that come with the app.
    pub default_provider: Option<String>,
    /// Picks; stages left out go back to the next level.
    pub stages: Vec<StageAgentPickBody>,
}

/// Pick of one stage.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct StageAgentPickBody {
    /// Stage token.
    pub stage: String,
    /// Agent profile.
    pub profile_slug: Option<String>,
    /// CLI.
    pub provider_slug: Option<String>,
}

impl From<GetStageAgentsOutput> for StageAgentsDto {
    fn from(value: GetStageAgentsOutput) -> Self {
        let picked = value.picked;
        let stages = value
            .agents
            .into_iter()
            .map(|(stage, agent)| {
                let choice = picked.choice(stage);
                let (agent, missing_profile) = match agent {
                    Ok(agent) => (Some(ResolvedStageAgentDto::from(agent)), None),
                    Err(StageAgentError::ProfileNotFound(slug)) => (None, Some(slug)),
                    Err(StageAgentError::NoAgent) => (None, None),
                };
                StageAgentRowDto {
                    stage: stage.as_str().to_owned(),
                    profile_slug: choice
                        .and_then(|own| own.profile.as_ref())
                        .map(|slug| slug.as_str().to_owned()),
                    provider_slug: choice
                        .and_then(|own| own.provider.as_ref())
                        .map(|slug| slug.as_str().to_owned()),
                    agent,
                    missing_profile,
                }
            })
            .collect();
        Self {
            default_provider: picked.default_provider().map(|slug| slug.as_str().to_owned()),
            stages,
        }
    }
}

impl From<StageAgent> for ResolvedStageAgentDto {
    fn from(value: StageAgent) -> Self {
        let profile = value.profile.as_ref();
        Self {
            profile_slug: profile.map(|own| own.slug().as_str().to_owned()),
            profile_name: profile.map(|own| own.name().to_owned()),
            provider_slug: value.provider.as_str().to_owned(),
            origin: value.origin.as_str().to_owned(),
        }
    }
}
