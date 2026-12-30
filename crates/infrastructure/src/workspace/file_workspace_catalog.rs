//! [`FileWorkspaceCatalog`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use application::workspace::ports::WorkspaceCatalog;
use async_trait::async_trait;
use domain::{Workspace, WorkspaceId, WorkspaceName};
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::atomic_write;

/// JSON catalog in the configuration folder.
pub struct FileWorkspaceCatalog {
    path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredWorkspace {
    id: String,
    name: String,
    project_ids: Vec<String>,
}

impl FileWorkspaceCatalog {
    /// Catalog at `config_dir/workspaces.json`.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join("workspaces.json") }
    }

    async fn read(&self) -> Result<Vec<StoredWorkspace>, PortError> {
        match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| PortError::unreadable("workspace.unreadable", e)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(PortError::Io(format!("read workspaces: {error}"))),
        }
    }

    async fn write(&self, rows: &[StoredWorkspace]) -> Result<(), PortError> {
        let bytes = serde_json::to_vec_pretty(rows)
            .map_err(|e| PortError::Repository(format!("encode workspaces: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}

fn to_domain(row: StoredWorkspace) -> Result<Workspace, PortError> {
    Workspace::new(
        WorkspaceId::new(row.id).map_err(PortError::rejected)?,
        WorkspaceName::new(row.name).map_err(PortError::rejected)?,
        row.project_ids,
    )
    .map_err(PortError::rejected)
}

fn from_domain(workspace: &Workspace) -> StoredWorkspace {
    StoredWorkspace {
        id: workspace.id().as_str().to_owned(),
        name: workspace.name().to_owned(),
        project_ids: workspace.project_ids().to_vec(),
    }
}

#[async_trait]
impl WorkspaceCatalog for FileWorkspaceCatalog {
    async fn list(&self) -> Result<Vec<Workspace>, PortError> {
        let mut items = Vec::new();
        for row in self.read().await? {
            items.push(to_domain(row)?);
        }
        Ok(items)
    }

    async fn find(&self, id: &WorkspaceId) -> Result<Option<Workspace>, PortError> {
        Ok(self.list().await?.into_iter().find(|own| own.id() == id))
    }

    async fn save(&self, workspace: &Workspace) -> Result<(), PortError> {
        let mut rows = self.read().await?;
        rows.retain(|own| own.id != workspace.id().as_str());
        rows.push(from_domain(workspace));
        self.write(&rows).await
    }

    async fn remove(&self, id: &WorkspaceId) -> Result<(), PortError> {
        let mut rows = self.read().await?;
        rows.retain(|own| own.id != id.as_str());
        self.write(&rows).await
    }
}

#[cfg(test)]
mod tests {
    use super::FileWorkspaceCatalog;
    use application::workspace::ports::WorkspaceCatalog;
    use domain::{Workspace, WorkspaceId, WorkspaceName};
    use tempfile::TempDir;

    #[tokio::test]
    async fn a_workspace_survives_a_restart() {
        let dir = TempDir::new().expect("temp");
        let catalog = FileWorkspaceCatalog::new(dir.path());
        let workspace = Workspace::new(
            WorkspaceId::new("sansys").expect("id"),
            WorkspaceName::new("Sansys").expect("name"),
            vec!["sansys-shared".into(), "sansys-pay".into()],
        )
        .expect("workspace");
        catalog.save(&workspace).await.expect("save");
        let again = FileWorkspaceCatalog::new(dir.path());
        let found = again.find(workspace.id()).await.expect("find").expect("present");
        assert_eq!(found.project_ids().len(), 2);
    }
}
