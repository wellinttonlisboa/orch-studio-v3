//! [`AgentTask`].

use super::AgentMemory;
use crate::{AgentExecutionSettings, ConnectedMcpServer};

/// One prompt for one provider CLI, with the settings it runs under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentTask {
    /// Provider CLI that runs the prompt.
    pub provider_slug: String,
    /// Full prompt text.
    pub prompt: String,
    /// Model, effort, ceiling and instructions.
    pub settings: AgentExecutionSettings,
    /// MCP servers the agent may call.
    pub mcp_servers: Vec<ConnectedMcpServer>,
    /// What the CLI knows from earlier runs, and whether it keeps this one.
    pub memory: AgentMemory,
}
