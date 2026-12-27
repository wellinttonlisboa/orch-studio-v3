//! [`HeadlessCli`].

use std::path::Path;

use application::shared::ports::PortError;
use domain::AgentTask;

use super::{HeadlessInvocation, RunFiles};
use crate::agent::output::{AgentOutputReader, PlainTextReader, ToolNames};

/// How one provider CLI runs a task without a terminal.
///
/// Nobody can answer a permission prompt in these runs, so every implementation must make the CLI
/// refuse what the ceiling does not grant.
pub trait HeadlessCli: Send + Sync {
    /// Slug the provider adapter registers.
    fn provider_slug(&self) -> &'static str;

    /// Arguments and standard input for `task`.
    ///
    /// Every server in `task.mcp_servers` must reach the agent with its tools allowed. Credentials
    /// go through `files` or the environment, never through the arguments, which any user can list.
    fn invocation(
        &self,
        program: &Path,
        task: &AgentTask,
        files: &mut RunFiles,
    ) -> Result<HeadlessInvocation, PortError>;

    /// Understands the output that [`Self::invocation`] asks for. Plain text by default.
    fn reader(&self, _tools: ToolNames) -> Box<dyn AgentOutputReader> {
        Box::new(PlainTextReader::default())
    }
}
