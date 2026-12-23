//! [`StartTerminalSessionHandler`].

use orch_domain::{AgentKindSlug, ProjectId, TerminalSessionId};

use super::output::StartTerminalSessionOutput;
use super::query::StartTerminalSessionQuery;
use crate::agent::ports::AgentRegistry;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::terminal::ports::{PtyRunner, SpawnPtyRequest};

/// Spawns an agent or shell PTY for the active project.
pub struct StartTerminalSessionHandler<'a> {
    projects: &'a dyn ProjectRepository,
    agents: &'a dyn AgentRegistry,
    pty: &'a dyn PtyRunner,
    clock: &'a dyn Clock,
}

impl<'a> StartTerminalSessionHandler<'a> {
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        agents: &'a dyn AgentRegistry,
        pty: &'a dyn PtyRunner,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { projects, agents, pty, clock }
    }

    pub async fn handle(
        &self,
        query: StartTerminalSessionQuery,
    ) -> Result<StartTerminalSessionOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project = self
            .projects
            .find_by_id(&project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;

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

        let request = SpawnPtyRequest {
            session_id,
            working_directory: project.path().clone(),
            agent_slug,
            program,
            args,
        };

        let session = self.pty.spawn(request).await?;
        Ok(StartTerminalSessionOutput { session })
    }
}
