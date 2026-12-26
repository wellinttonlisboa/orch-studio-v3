//! Analyze project use case.

use crate::agent::ports::AgentRegistry;
use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::WorkspaceInspector;
use crate::shared::ports::PortError;
use orch_domain::{GitBranchCatalog, ProjectAnalysis, ProjectPath};

/// Path to inspect on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzeProjectQuery {
    /// Workspace root directory.
    pub path: String,
}

/// Analysis handler result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzeProjectOutput {
    /// Inspection snapshot.
    pub analysis: ProjectAnalysis,
    /// Branch catalog when the path is a git repository.
    pub git_branches: Option<GitBranchCatalog>,
}

/// Analyzes a workspace directory and counts installed agents.
pub struct AnalyzeProjectHandler<'a> {
    inspector: &'a dyn WorkspaceInspector,
    agents: &'a dyn AgentRegistry,
    git_inspector: &'a dyn GitWorkspaceInspector,
}

impl<'a> AnalyzeProjectHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        inspector: &'a dyn WorkspaceInspector,
        agents: &'a dyn AgentRegistry,
        git_inspector: &'a dyn GitWorkspaceInspector,
    ) -> Self {
        Self { inspector, agents, git_inspector }
    }

    /// Executes analysis.
    pub async fn handle(
        &self,
        query: AnalyzeProjectQuery,
    ) -> Result<AnalyzeProjectOutput, PortError> {
        let path = ProjectPath::new(query.path.as_str())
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
        let git_branches = if analysis.is_git_repo() {
            let inspection = self.git_inspector.inspect(&path).await?;
            Some(GitBranchCatalog::new(
                inspection.local_branches().to_vec(),
                inspection.remote_branches().to_vec(),
                inspection.suggested_default_base_branch().map(str::to_owned),
            ))
        } else {
            None
        };

        Ok(AnalyzeProjectOutput { analysis, git_branches })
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
