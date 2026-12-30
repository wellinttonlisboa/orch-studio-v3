//! [`AgentTask`].

use super::AgentMemory;
use crate::{AdditionalRoot, AgentExecutionSettings, ConnectedMcpServer, ImageKind};

/// A picture on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskImage {
    /// Where it is.
    pub path: String,
    /// Its format.
    pub kind: ImageKind,
}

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
    /// Pictures that the agent sees with the prompt.
    pub images: Vec<TaskImage>,
    /// What the CLI knows from earlier runs, and whether it keeps this one.
    pub memory: AgentMemory,
    /// Secondary roots of the project, mounted for this run.
    pub additional_roots: Vec<AdditionalRoot>,
}
