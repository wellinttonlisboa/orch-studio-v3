//! [`AnalyzeProjectHandler`].

use orch_domain::ProjectPath;

use super::output::AnalyzeProjectOutput;
use super::query::AnalyzeProjectQuery;
use crate::agent::ports::AgentRegistry;
use crate::project::ports::WorkspaceInspector;
use crate::shared::ports::PortError;

/// Analyzes a workspace directory and counts installed agents.
pub struct AnalyzeProjectHandler<'a> {
    inspector: &'a dyn WorkspaceInspector,
    agents: &'a dyn AgentRegistry,
}

impl<'a> AnalyzeProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(inspector: &'a dyn WorkspaceInspector, agents: &'a dyn AgentRegistry) -> Self {
        Self { inspector, agents }
    }

    /// Executes analysis.
    pub async fn handle(
        &self,
        query: AnalyzeProjectQuery,
    ) -> Result<AnalyzeProjectOutput, PortError> {
        let _path = ProjectPath::new(query.path.as_str())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut analysis = self.inspector.analyze(query.path.as_str()).await?;
        let installed_count = self.count_installed_agents().await?;
        analysis = orch_domain::ProjectAnalysis::new(
            analysis.root_path().to_owned(),
            analysis.directory_exists(),
            analysis.is_git_repo(),
            analysis.git_branch().map(str::to_owned),
            analysis.has_orch_v3(),
            analysis.has_agents_md(),
            analysis.detected_stacks().to_vec(),
            installed_count,
        );
        Ok(AnalyzeProjectOutput { analysis })
    }

    async fn count_installed_agents(&self) -> Result<u32, PortError> {
        let mut count = 0_u32;
        for provider in self.agents.providers() {
            let detected = provider.detect().await?;
            if detected.installed() {
                count = count.saturating_add(1);
            }
        }
        Ok(count)
    }
}
