//! [`AgentTask`].

use crate::AgentExecutionSettings;

/// One prompt for one provider CLI, with the settings it runs under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentTask {
    /// Provider CLI that runs the prompt.
    pub provider_slug: String,
    /// Full prompt text.
    pub prompt: String,
    /// Model, effort, ceiling and instructions.
    pub settings: AgentExecutionSettings,
}
