//! [`SqliteProjectRepository`].

use std::path::{Path, PathBuf};

use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{
    DisplayName, Project, ProjectCatalogFields, ProjectHealthStatus, ProjectId, ProjectKind,
    ProjectPath,
};
use tracing::warn;

use super::stored_project::{StoredProject, StoredProjectIcon};
use crate::shared::database::{Database, Records};

/// Registered projects of this machine.
pub struct SqliteProjectRepository {
    projects: Records<StoredProject>,
}

impl SqliteProjectRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { projects: Records::new(database, "project") }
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
            icon: catalog.icon().map(Into::into),
            archived_at_unix_ms: catalog.archived_at_unix_ms(),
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
        )
        .with_icon(row.icon.and_then(StoredProjectIcon::read))
        .with_archived_at(row.archived_at_unix_ms);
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
impl ProjectRepository for SqliteProjectRepository {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        let rows = self.projects.all("").await?;
        let read = rows.into_iter().filter_map(|row| {
            Self::project_from_row(row)
                .inspect_err(|error| warn!(%error, "skip invalid stored project"))
                .ok()
        });
        Ok(read.collect())
    }

    async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
        self.projects.find("", id.as_str()).await?.map(Self::project_from_row).transpose()
    }

    async fn save(&self, project: &Project) -> Result<(), PortError> {
        self.projects.save("", project.id().as_str(), &Self::row_from(project)).await
    }

    async fn remove(&self, id: &ProjectId) -> Result<(), PortError> {
        if self.projects.delete("", id.as_str()).await? {
            Ok(())
        } else {
            Err(PortError::missing("project.not_found", ""))
        }
    }
}

/// Configuration folder of the user.
#[must_use]
pub fn default_config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("code-studio")
}

/// Ensures the config directory exists.
pub async fn ensure_config_dir(path: &Path) -> Result<(), PortError> {
    tokio::fs::create_dir_all(path).await.map_err(|e| PortError::Repository(format!("mkdir: {e}")))
}

#[cfg(test)]
mod tests {
    use domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;

    #[tokio::test]
    async fn save_list_roundtrip() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = SqliteProjectRepository::new(Database::in_dir(dir.path()));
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
}
