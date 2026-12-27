//! [`HeadlessCli`].

use std::path::Path;

use application::shared::ports::PortError;
use domain::AgentTask;

use super::{HeadlessInvocation, RunFiles};
use crate::agent::dialogue::AgentDialogue;
use crate::agent::output::{AgentOutputReader, PlainTextReader, ToolNames};

/// A command line and who talks with the program that it starts.
pub type Conversation = (HeadlessInvocation, Box<dyn AgentDialogue>);

/// How one provider CLI runs a task without a terminal.
///
/// The CLI must refuse what the ceiling does not grant, or ask through [`Self::conversation`].
pub trait HeadlessCli: Send + Sync {
    /// Slug the provider adapter registers.
    fn provider_slug(&self) -> &'static str;

    /// Arguments and standard input for `task`, when nobody is there to answer.
    ///
    /// Every server in `task.mcp_servers` must reach the agent with its tools allowed. Credentials
    /// go through `files` or the environment, never through the arguments, which any user can list.
    fn invocation(
        &self,
        program: &Path,
        task: &AgentTask,
        files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError>;

    /// The same, for a run where a person may answer, with the dialogue that carries the prompt.
    /// Nothing when the CLI has no way to wait, and then it runs as if nobody were there.
    fn conversation(
        &self,
        _task: &AgentTask,
        _folder: &Path,
        _tools: ToolNames,
        _files: &mut RunFiles,
    ) -> Result<Option<Conversation>, PortError> {
        Ok(None)
    }

    /// Understands the output that [`Self::invocation`] asks for. Plain text by default.
    fn reader(&self, _tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(PlainTextReader::default())
    }
}
