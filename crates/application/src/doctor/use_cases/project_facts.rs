//! [`ProjectFacts`] what the checks of a project look at.

use domain::{GitWorkspaceInspection, Project, ProjectAnalysis};

use crate::git::ports::GitWorkspaceInspector;
use crate::project::ports::{ProjectConfigReader, ProjectConfigSnapshot, WorkspaceInspector};
use crate::shared::ports::PortError;

/// What the folder of a project has, read once.
#[derive(Debug, Clone)]
pub struct ProjectFacts {
    /// The folder and its files.
    pub folder: ProjectAnalysis,
    /// Whether the app can write there.
    pub writable: bool,
    /// Its repository.
    pub git: GitWorkspaceInspection,
    /// Its configuration.
    pub config: ProjectConfigSnapshot,
    /// Whether the file of its MCP servers can be read.
    pub mcp_valid: bool,
}

/// Reads the facts of a project.
#[derive(Clone, Copy)]
pub struct ProjectFactsReader<'a> {
    /// Reads the folder.
    pub inspector: &'a dyn WorkspaceInspector,
    /// Reads the repository.
    pub git_inspector: &'a dyn GitWorkspaceInspector,
    /// Reads the configuration.
    pub config_reader: &'a dyn ProjectConfigReader,
}

impl ProjectFactsReader<'_> {
    /// Reads them now.
    pub async fn read(&self, project: &Project) -> Result<ProjectFacts, PortError> {
        let path = project.path();
        Ok(ProjectFacts {
            folder: self.inspector.analyze(path.as_str()).await?,
            writable: self.inspector.is_writable(path.as_str()).await?,
            git: self.git_inspector.inspect(path).await?,
            config: self.config_reader.read(path).await?,
            mcp_valid: self.config_reader.mcp_config_valid(path).await?,
        })
    }
}
