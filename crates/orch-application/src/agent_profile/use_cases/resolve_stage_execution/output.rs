//! [`StageExecution`].

use orch_domain::{AgentExecutionSettings, AgentTask, ConnectedMcpServer};

/// Everything a stage run needs besides its prompt.
#[derive(Debug, Clone)]
pub struct StageExecution {
    /// Provider CLI that runs the stage.
    pub provider_slug: String,
    /// Model, effort, ceiling and instructions.
    pub settings: AgentExecutionSettings,
    /// MCP servers the agent may call.
    pub mcp_servers: Vec<ConnectedMcpServer>,
}

impl StageExecution {
    /// Completes the run with its prompt.
    pub fn into_task(self, prompt: String) -> AgentTask {
        AgentTask {
            provider_slug: self.provider_slug,
            prompt,
            settings: self.settings,
            mcp_servers: self.mcp_servers,
        }
    }
}
