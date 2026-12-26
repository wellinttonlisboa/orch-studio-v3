//! [`ProjectStageAgents`].

use orch_domain::{
    CardStage, EffectiveAgentProfile, StageAgent, StageAgentChoice, StageAgentError, StageAgents,
    resolve_stage_agent,
};

/// Everything that decides the agent of each stage.
#[derive(Debug, Clone)]
pub struct ProjectStageAgents {
    /// Picks of the project.
    pub project: StageAgents,
    /// Picks for every project.
    pub global: StageAgents,
    /// Profiles as the project sees them.
    pub profiles: Vec<EffectiveAgentProfile>,
}

impl ProjectStageAgents {
    /// Agent of a stage; `once` changes one run only.
    pub fn agent_of(
        &self,
        stage: CardStage,
        once: &StageAgentChoice,
    ) -> Result<StageAgent, StageAgentError> {
        resolve_stage_agent(stage, once, &self.project, &self.global, &self.profiles)
    }
}
