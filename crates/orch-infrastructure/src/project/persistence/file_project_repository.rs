//! File-backed [`ProjectRepository`].

use std::path::{Path, PathBuf};

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{
    DisplayName, Project, ProjectCatalogFields, ProjectHealthStatus, ProjectId, ProjectKind,
    ProjectPath,
};
use tracing::warn;

use super::projects_file_schema::{ProjectsFile, StoredProject};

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

    /// Overrides the config directory (tests / custom installs).
    #[must_use]
    pub fn with_config_dir(config_dir: PathBuf) -> Self {
        Self { config_dir }
    }

    /// Config directory path.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    async fn load_raw(&self) -> Result<ProjectsFile, PortError> {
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

    async fn persist(&self, file: &ProjectsFile) -> Result<(), PortError> {
        ensure_config_dir(&self.config_dir).await?;
        let path = self.config_dir.join(PROJECTS_FILE);
        let bytes = serde_json::to_vec_pretty(file)
            .map_err(|e| PortError::Repository(format!("encode projects: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }

    fn row_from(project: &Project) -> StoredProject {
        let catalog = project.catalog();
        StoredProject {
            id: project.id().as_str().to_owned(),
            display_name: project.display_name().as_str().to_owned(),
            path: project.path().as_str().to_owned(),
            favorite: catalog.favorite(),
            last_opened_at: catalog.last_opened_at().map(str::to_owned),
            stack_tags: catalog.stack_tags().to_vec(),
            kind: catalog.kind().as_str().to_owned(),
            health_status: catalog.health_status().as_str().to_owned(),
        }
    }

    fn project_from_row(row: StoredProject) -> Result<Project, PortError> {
        let kind =
            ProjectKind::parse(&row.kind).map_err(|e| PortError::Repository(e.to_string()))?;
        let health_status = ProjectHealthStatus::parse(&row.health_status)
            .map_err(|e| PortError::Repository(e.to_string()))?;
        let catalog = ProjectCatalogFields::new(
            row.favorite,
            row.last_opened_at,
            row.stack_tags,
            kind,
            health_status,
        );
        Project::new(
            ProjectId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?,
            DisplayName::new(row.display_name).map_err(|e| PortError::Repository(e.to_string()))?,
            ProjectPath::new(row.path).map_err(|e| PortError::Repository(e.to_string()))?,
            catalog,
        )
        .map_err(|e| PortError::Repository(e.to_string()))
    }
}

#[async_trait::async_trait]
impl ProjectRepository for FileProjectRepository {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        let file = self.load_raw().await?;
        let mut projects = Vec::with_capacity(file.projects.len());
        for row in file.projects {
            match Self::project_from_row(row) {
                Ok(project) => projects.push(project),
                Err(err) => warn!(error = %err, "skip invalid stored project"),
            }
        }
        Ok(projects)
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        let file = self.load_raw().await?;
        for row in file.projects {
            if row.id == id.as_str() {
                return Self::project_from_row(row).map(Some);
            }
        }
        Ok(None)
    }

    async fn save(&self, project: &Project) -> Result<(), PortError> {
        let mut file = self.load_raw().await?;
        let row = Self::row_from(project);
        if let Some(existing) = file.projects.iter_mut().find(|p| p.id == row.id) {
            *existing = row;
        } else {
            file.projects.push(row);
        }
        self.persist(&file).await
    }

    async fn remove(&self, id: &ProjectId) -> Result<(), PortError> {
        let mut file = self.load_raw().await?;
        let len_before = file.projects.len();
        file.projects.retain(|p| p.id != id.as_str());
        if file.projects.len() == len_before {
            return Err(PortError::Repository("project not in store".to_owned()));
        }
        self.persist(&file).await
    }
}

/// Ensures the config directory exists.
pub async fn ensure_config_dir(path: &Path) -> Result<(), PortError> {
    tokio::fs::create_dir_all(path).await.map_err(|e| PortError::Repository(format!("mkdir: {e}")))
}

#[cfg(test)]
mod tests {
    use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;

    #[tokio::test]
    async fn save_list_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = FileProjectRepository::with_config_dir(dir.path().to_path_buf());
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().join("ws").to_string_lossy()).expect("path"),
        )
        .expect("project");
        repo.save(&project).await.expect("save");
        let list = repo.list().await.expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id().as_str(), "demo");
    }

    #[tokio::test]
    async fn deserializes_legacy_rows_without_catalog_fields() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = FileProjectRepository::with_config_dir(dir.path().to_path_buf());
        ensure_config_dir(dir.path()).await.expect("mkdir");
        let legacy = serde_json::json!({
            "projects": [{
                "id": "legacy",
                "display_name": "Legacy",
                "path": "/tmp/legacy"
            }]
        });
        tokio::fs::write(
            dir.path().join(PROJECTS_FILE),
            serde_json::to_vec_pretty(&legacy).unwrap(),
        )
        .await
        .expect("write");
        let list = repo.list().await.expect("list");
        assert_eq!(list.len(), 1);
        assert!(!list[0].catalog().favorite());
        assert_eq!(list[0].catalog().kind(), ProjectKind::Repository);
    }
}
