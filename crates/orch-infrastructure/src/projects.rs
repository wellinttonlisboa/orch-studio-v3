//! Local project repository scaffold (JSON config under the Orch config directory).

use std::path::{Path, PathBuf};

use orch_application::dto::ProjectDto;
use orch_application::ports::{PortError, ProjectRepository};
use orch_domain::{Project, ProjectId, ProjectPath};
use serde::{Deserialize, Serialize};
use tracing::warn;

const PROJECTS_FILE: &str = "projects.json";

/// On-disk schema for registered projects (v3-only format).
#[derive(Debug, Deserialize, Serialize)]
struct ProjectsFile {
    projects: Vec<StoredProject>,
}

#[derive(Debug, Deserialize, Serialize)]
struct StoredProject {
    id: String,
    display_name: String,
    path: String,
}

/// Reads `projects.json` from the Orch config directory.
pub struct FileProjectRepository {
    config_dir: PathBuf,
}

impl FileProjectRepository {
    /// Uses the platform-specific Orch config directory.
    #[must_use]
    pub fn default_config() -> Self {
        let config_dir =
            dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("orch-studio");
        Self { config_dir }
    }

    /// Overrides the config directory (tests / custom deployments).
    #[must_use]
    pub fn with_config_dir(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    /// Returns the directory containing `projects.json`.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    async fn load_file(&self) -> Result<ProjectsFile, PortError> {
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
    async fn list_projects(&self) -> Result<Vec<ProjectDto>, PortError> {
        let file = self.load_file().await?;
        let mut dtos = Vec::with_capacity(file.projects.len());
        for stored in file.projects {
            match Project::new(
                ProjectId::new(&stored.id).map_err(|e| PortError::Repository(e.to_string()))?,
                stored.display_name.clone(),
                ProjectPath::new(&stored.path).map_err(|e| PortError::Repository(e.to_string()))?,
            ) {
                Ok(project) => {
                    dtos.push(ProjectDto {
                        id: project.id().as_str().to_owned(),
                        display_name: project.display_name().to_owned(),
                        path: project.path().as_str().to_owned(),
                    });
                }
                Err(err) => {
                    warn!(project_id = %stored.id, error = %err, "skipping invalid stored project");
                }
            }
        }
        Ok(dtos)
    }
}

/// Ensures the config directory exists (called during runtime bootstrap).
pub async fn ensure_config_dir(path: &Path) -> Result<(), PortError> {
    tokio::fs::create_dir_all(path)
        .await
        .map_err(|e| PortError::Repository(format!("create config dir: {e}")))
}
