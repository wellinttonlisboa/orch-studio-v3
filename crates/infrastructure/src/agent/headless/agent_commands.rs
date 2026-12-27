//! [`AgentCommands`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use domain::AgentTask;

use super::HeadlessInvocation;
use crate::agent::dialogue::AgentDialogue;

/// Program to start for a task and how to call it.
pub struct AgentCommand {
    pub program: PathBuf,
    pub invocation: HeadlessInvocation,
    /// Talks with the program while it works.
    pub dialogue: Box<dyn AgentDialogue>,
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
