//! [`StartTerminalSessionHandler`].

use orch_domain::{AgentKindSlug, ProjectId, ShellWorkingDirectory, TerminalSessionId};

use super::output::StartTerminalSessionOutput;
use super::query::StartTerminalSessionQuery;
use crate::agent::ports::AgentRegistry;
use crate::shared::ports::{Clock, PortError};
use crate::terminal::ports::{PtyRunner, ShellWorkingDirectoryResolver, SpawnPtyRequest};

/// Spawns an agent or shell PTY for a project or global cwd.
pub struct StartTerminalSessionHandler<'a> {
    agents: &'a dyn AgentRegistry,
    pty: &'a dyn PtyRunner,
    clock: &'a dyn Clock,
    cwd_resolver: &'a dyn ShellWorkingDirectoryResolver,
}

impl<'a> StartTerminalSessionHandler<'a> {
    #[must_use]
    pub const fn new(
        agents: &'a dyn AgentRegistry,
        pty: &'a dyn PtyRunner,
        clock: &'a dyn Clock,
        cwd_resolver: &'a dyn ShellWorkingDirectoryResolver,
    ) -> Self {
        Self { agents, pty, clock, cwd_resolver }
    }

    pub async fn handle(
        &self,
        query: StartTerminalSessionQuery,
    ) -> Result<StartTerminalSessionOutput, PortError> {
        let project_id = match query.project_id {
            Some(raw) => {
                Some(ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?)
            }
            None => None,
        };
        let working_directory = match query.working_directory {
            Some(raw) => Some(
                ShellWorkingDirectory::new(raw)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            ),
            None => None,
        };
        let cwd =
            self.cwd_resolver.resolve(project_id.as_ref(), working_directory.as_ref()).await?;

        let session_id = TerminalSessionId::new(format!("term-{}", self.clock.unix_millis()))
            .map_err(|e| PortError::Validation(e.to_string()))?;

        let mut agent_slug: Option<AgentKindSlug> = None;
        let mut program = String::new();
        let args = Vec::new();

        if let Some(slug_raw) = query.agent_slug {
            let slug =
                AgentKindSlug::new(slug_raw).map_err(|e| PortError::Validation(e.to_string()))?;
            let slug_str = slug.as_str();
            let provider = self
                .agents
                .providers()
                .iter()
                .find(|p| p.kind().slug().as_str() == slug_str)
                .ok_or_else(|| PortError::Validation(format!("unknown agent slug: {slug_str}")))?;
            let detected = provider.detect().await?;
            program = detected
                .executable_path()
                .ok_or_else(|| PortError::Agent(format!("agent not installed: {slug_str}")))?
                .to_owned();
            agent_slug = Some(slug);
        }

        let request =
            SpawnPtyRequest { session_id, working_directory: cwd, agent_slug, program, args };

        let session = self.pty.spawn(request).await?;
        Ok(StartTerminalSessionOutput { session })
    }
}
