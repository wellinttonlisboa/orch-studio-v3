//! [`HeadlessCli`].

use std::path::Path;

use orch_application::shared::ports::PortError;
use orch_domain::AgentTask;

use super::{HeadlessInvocation, RunFiles};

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

    /// The agent's answer inside the captured standard output.
    fn answer(&self, stdout: &str) -> String {
        stdout.trim().to_owned()
    }
}
