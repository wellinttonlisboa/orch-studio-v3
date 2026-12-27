//! [`HeadlessCli`].

use std::path::Path;

use application::shared::ports::PortError;
use domain::AgentTask;

use super::{HeadlessInvocation, RunFiles};
use crate::agent::dialogue::{AgentDialogue, Monologue};
use crate::agent::output::{AgentOutputReader, ToolNames};

/// A command line and who talks with the program that it starts.
pub type Conversation = (HeadlessInvocation, Box<dyn AgentDialogue>);

/// What a CLI works with.
pub struct Workplace<'a> {
    pub program: &'a Path,
    /// Folder of the project.
    pub folder: &'a Path,
    /// Configuration files that live as long as the run.
    pub files: &'a mut RunFiles,
    /// Turns the names of its tools into items.
    pub tools: ToolNames,
}

/// How one provider CLI runs a task without a terminal.
///
/// The CLI must refuse what the ceiling does not grant, or ask through its dialogue.
pub trait HeadlessCli: Send + Sync {
    /// Slug the provider adapter registers.
    fn provider_slug(&self) -> &'static str;

    /// How to start `task`, and how to talk with the CLI while it works.
    ///
    /// Every server in `task.mcp_servers` must reach the agent with its tools allowed. Credentials
    /// go through files or the environment, never through the arguments, which any user can list.
    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError>;
}

/// A CLI that gets the whole task when it starts, and only writes from then on.
pub(super) fn monologue(
    invocation: HeadlessInvocation,
    reader: impl AgentOutputReader + 'static,
) -> Conversation {
    (invocation, Box::new(Monologue(Box::new(reader))))
}
