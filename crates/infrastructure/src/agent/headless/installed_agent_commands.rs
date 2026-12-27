//! [`InstalledAgentCommands`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::agent::ports::AgentRegistry;
use application::shared::ports::PortError;
use domain::AgentTask;

use super::{AgentCommand, AgentCommands, HeadlessClis};

/// Commands of the agent CLIs found on this machine.
pub struct InstalledAgentCommands {
    agents: Arc<dyn AgentRegistry>,
    clis: HeadlessClis,
}

impl InstalledAgentCommands {
    /// Run files go under `run_files_root`, a folder of the application.
    #[must_use]
    pub fn new(agents: Arc<dyn AgentRegistry>, run_files_root: PathBuf) -> Self {
        Self { agents, clis: HeadlessClis::builtin(run_files_root) }
    }

    async fn executable(&self, provider_slug: &str) -> Result<PathBuf, PortError> {
        let provider = self
            .agents
            .providers()
            .iter()
            .find(|provider| provider.kind().slug().as_str() == provider_slug)
            .ok_or_else(|| {
                PortError::invalid("agent.unknown_provider", provider_slug.to_string())
            })?;
        let detected = provider.detect().await?;
        detected.executable_path().map(PathBuf::from).ok_or_else(|| PortError::Refused {
            code: "agent.not_installed",
            subject: provider_slug.to_string(),
        })
    }
}

#[async_trait::async_trait]
impl AgentCommands for InstalledAgentCommands {
    async fn command_for(
        &self,
        task: &AgentTask,
        working_directory: &Path,
    ) -> Result<AgentCommand, PortError> {
        let program = self.executable(&task.provider_slug).await?;
        let invocation = self.clis.invocation(&program, task).await?;
        let reader = self.clis.reader(task, working_directory)?;
        Ok(AgentCommand { program, invocation, reader })
    }
}
