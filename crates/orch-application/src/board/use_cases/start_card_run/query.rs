//! Query for starting a stage agent run.

/// Starts an agent CLI run for the card's current or requested stage.
pub struct StartCardRunQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Optional stage token; defaults to card's current stage.
    pub stage: Option<String>,
    /// Agent for this run only; defaults to the one of the stage.
    pub profile_slug: Option<String>,
    /// CLI for this run only; defaults to the one of the agent.
    pub provider_slug: Option<String>,
    /// Optional prompt override.
    pub prompt: Option<String>,
}
