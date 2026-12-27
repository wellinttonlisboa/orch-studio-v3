//! [`AgentCommands`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use domain::AgentTask;

use super::HeadlessInvocation;
use crate::agent::output::AgentOutputReader;

/// Program to start for a task and how to call it.
pub struct AgentCommand {
    pub program: PathBuf,
    pub invocation: HeadlessInvocation,
    /// Understands what the program writes.
    pub reader: Box<dyn AgentOutputReader>,
}

/// Turns a task into the command of the agent that works on it.
#[async_trait::async_trait]
pub trait AgentCommands: Send + Sync {
    /// Fails when nothing here can run the task.
    async fn command_for(
        &self,
        task: &AgentTask,
        working_directory: &Path,
    ) -> Result<AgentCommand, PortError>;
}
