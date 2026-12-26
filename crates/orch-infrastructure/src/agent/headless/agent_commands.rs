//! [`AgentCommands`].

use std::path::PathBuf;

use orch_application::shared::ports::PortError;
use orch_domain::AgentTask;

use super::HeadlessInvocation;

/// Program to start for a task and how to call it.
pub struct AgentCommand {
    pub program: PathBuf,
    pub invocation: HeadlessInvocation,
}

/// Turns a task into the command of the agent that works on it.
#[async_trait::async_trait]
pub trait AgentCommands: Send + Sync {
    /// Fails when nothing here can run the task.
    async fn command_for(&self, task: &AgentTask) -> Result<AgentCommand, PortError>;
}
