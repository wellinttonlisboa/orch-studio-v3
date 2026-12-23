//! File-backed [`ProjectRepository`].

use std::path::{Path, PathBuf};

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use tracing::warn;

use super::projects_file_schema::ProjectsFile;

const PROJECTS_FILE: &str = "projects.json";

/// Reads `projects.json` under the Orch config directory.
pub struct FileProjectRepository {
    config_dir: PathBuf,
}

impl FileProjectRepository {
    /// Default config dir (`~/.config/orch-studio`).
    #[must_use]
    pub fn default_config() -> Self {
        let config_dir =
            dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("orch-studio");
        Self { config_dir }
    }

    /// Config directory path.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    async fn load(&self) -> Result<ProjectsFile, PortError> {
        let path = self.config_dir.join(PROJECTS_FILE);
        if !path.exists() {
            return Ok(ProjectsFile { projects: vec![] });
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))
    }
}

#[async_trait::async_trait]
impl ProjectRepository for FileProjectRepository {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        let file = self.load().await?;
        let mut projects = Vec::with_capacity(file.projects.len());
        for row in file.projects {
            match Project::new(
                ProjectId::new(&row.id).map_err(|e| PortError::Repository(e.to_string()))?,
                DisplayName::new(row.display_name)
                    .map_err(|e| PortError::Repository(e.to_string()))?,
                ProjectPath::new(&row.path).map_err(|e| PortError::Repository(e.to_string()))?,
            ) {
                Ok(project) => projects.push(project),
                Err(err) => {
                    warn!(project_id = %row.id, error = %err, "skip invalid stored project");
                }
            }
        }
        Ok(projects)
    }
}

/// Ensures the config directory exists.
pub async fn ensure_config_dir(path: &Path) -> Result<(), PortError> {
    tokio::fs::create_dir_all(path).await.map_err(|e| PortError::Repository(format!("mkdir: {e}")))
}
