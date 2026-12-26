//! [`SaveStageAgentsQuery`].

use super::stage_agent_input::StageAgentInput;

/// Replaces the picks of a project or, without one, of every project.
#[derive(Debug, Clone)]
pub struct SaveStageAgentsQuery {
    /// Project id.
    pub project_id: Option<String>,
    /// CLI for the profiles that come with the app.
    pub default_provider: Option<String>,
    /// Picks by stage; stages left out go back to the next level.
    pub stages: Vec<StageAgentInput>,
}
