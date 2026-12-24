//! Filesystem [`ShellWorkingDirectoryResolver`].

use std::path::Path;
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_application::terminal::ports::ShellWorkingDirectoryResolver;
use orch_domain::{ProjectId, ProjectPath, ShellWorkingDirectory};

use crate::shared::safe_project_path::resolve_safe_relative_path;

/// Resolves terminal cwd from project roots and home.
pub struct FsShellWorkingDirectoryResolver {
    projects: Arc<dyn ProjectRepository>,
}

impl FsShellWorkingDirectoryResolver {
    /// Creates the resolver.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }
}

#[async_trait::async_trait]
impl ShellWorkingDirectoryResolver for FsShellWorkingDirectoryResolver {
    fn default_global_cwd(&self) -> Result<ShellWorkingDirectory, PortError> {
        let home = dirs::home_dir().unwrap_or_else(|| Path::new(".").to_path_buf());
        ShellWorkingDirectory::new(home.to_string_lossy().into_owned())
            .map_err(|e| PortError::Validation(e.to_string()))
    }

    async fn resolve(
        &self,
        project_id: Option<&ProjectId>,
        working_directory: Option<&ShellWorkingDirectory>,
    ) -> Result<ProjectPath, PortError> {
        if let Some(id) = project_id {
            let project = self
                .projects
                .find_by_id(id)
                .await?
                .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
            let path = match working_directory {
                Some(dir) => {
                    resolve_safe_relative_path(Path::new(project.path().as_str()), dir.as_str())?
                }
                None => Path::new(project.path().as_str()).to_path_buf(),
            };
            return ProjectPath::new(path.to_string_lossy())
                .map_err(|e| PortError::Validation(e.to_string()));
        }
        let cwd = match working_directory {
            Some(dir) => dir.clone(),
            None => self.default_global_cwd()?,
        };
        let path = Path::new(cwd.as_str());
        if !path.is_dir() {
            return Err(PortError::Validation(format!(
                "working directory is not a directory: {}",
                cwd.as_str()
            )));
        }
        ProjectPath::new(cwd.as_str()).map_err(|e| PortError::Validation(e.to_string()))
    }
}
