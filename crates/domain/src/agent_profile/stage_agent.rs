//! [`StageAgent`].

use super::aggregate::AgentProfile;
use super::stage_agent_origin::StageAgentOrigin;
use crate::AgentKindSlug;

/// Agent that works on a stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageAgent {
    /// Its profile; without one the run only reads.
    pub profile: Option<AgentProfile>,
    /// CLI that runs it.
    pub provider: AgentKindSlug,
    /// Who decided it.
    pub origin: StageAgentOrigin,
}
