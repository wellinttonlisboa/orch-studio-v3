//! File-backed [`AdrRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::knowledge::ports::AdrRepository;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::knowledge::AdrRecord;
use orch_domain::{Adr, AdrId, AdrStatus, ProjectId};

use super::knowledge_file_schema::StoredAdr;

const ORCH_DIR: &str = ".orch-v3";
const SUBDIR: &str = "adrs";

pub struct FileAdrRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileAdrRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn storage_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join("knowledge").join(SUBDIR)
    }

    async fn resolve_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Self::storage_dir(Path::new(project.path().as_str())))
    }

    async fn ensure_storage_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        Ok(dir)
    }

    fn from_row(row: StoredAdr) -> Result<Adr, PortError> {
        let id = AdrId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = AdrStatus::from_str_token(&row.status)
            .ok_or_else(|| PortError::Repository(format!("invalid adr status: {}", row.status)))?;
        Adr::restore(AdrRecord {
            id,
            title: row.title,
            context: row.context,
            decision: row.decision,
            consequences: row.consequences,
            status,
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        })
        .map_err(|e| PortError::Repository(e.to_string()))
    }

    fn to_row(adr: &Adr) -> StoredAdr {
        StoredAdr {
            id: adr.id().as_str().to_owned(),
            title: adr.title().to_owned(),
            context: adr.context().to_owned(),
            decision: adr.decision().to_owned(),
            consequences: adr.consequences().to_owned(),
            status: adr.status().as_str().to_owned(),
            created_at_unix_ms: adr.created_at_unix_ms(),
            updated_at_unix_ms: adr.updated_at_unix_ms(),
        }
    }
}

#[async_trait::async_trait]
impl AdrRepository for FileAdrRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Adr>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(err) => return Err(PortError::Repository(err.to_string())),
        };
        let mut out = Vec::new();
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Repository(e.to_string()))?
        {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let bytes =
                tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
            let row: StoredAdr =
                serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
            out.push(Self::from_row(row)?);
        }
        Ok(out)
    }

    async fn find_by_id(
        &self,
        project_id: &ProjectId,
        id: &AdrId,
    ) -> Result<Option<Adr>, PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if !path.exists() {
            return Ok(None);
        }
        let bytes =
            tokio::fs::read(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let row: StoredAdr =
            serde_json::from_slice(&bytes).map_err(|e| PortError::Repository(e.to_string()))?;
        Ok(Some(Self::from_row(row)?))
    }

    async fn save(&self, project_id: &ProjectId, item: &Adr) -> Result<(), PortError> {
        let dir = self.ensure_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", item.id().as_str()));
        let bytes = serde_json::to_vec_pretty(&Self::to_row(item))
            .map_err(|e| PortError::Repository(e.to_string()))?;
        tokio::fs::write(&path, bytes).await.map_err(|e| PortError::Repository(e.to_string()))
    }

    async fn delete(&self, project_id: &ProjectId, id: &AdrId) -> Result<(), PortError> {
        let dir = self.resolve_storage_dir(project_id).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if path.exists() {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| PortError::Repository(e.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{DisplayName, Project, ProjectPath};

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;

    #[tokio::test]
    async fn adr_roundtrip() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = Arc::new(SqliteProjectRepository::new(Database::in_dir(&config)));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save");
        let repo = FileAdrRepository::new(projects);
        let adr = Adr::new(AdrId::new("adr-1").expect("id"), "Title", "ctx", "dec", "cons", 1)
            .expect("adr");
        repo.save(project.id(), &adr).await.expect("save");
        let list = repo.list(project.id()).await.expect("list");
        assert_eq!(list.len(), 1);
    }

    #[tokio::test]
    async fn list_returns_empty_when_storage_dir_missing() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = Arc::new(SqliteProjectRepository::new(Database::in_dir(&config)));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save");
        let repo = FileAdrRepository::new(projects);
        let list = repo.list(project.id()).await.expect("list");
        assert_eq!(list.len(), 0);
    }

    #[tokio::test]
    async fn corrupt_status_token_fails_list() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = Arc::new(SqliteProjectRepository::new(Database::in_dir(&config)));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save");
        let storage = FileAdrRepository::storage_dir(Path::new(project.path().as_str()));
        tokio::fs::create_dir_all(&storage).await.expect("mkdir");
        let bad = storage.join("adr-bad.json");
        let json = r#"{
            "id": "adr-bad",
            "title": "T",
            "context": "",
            "decision": "",
            "consequences": "",
            "status": "bogus",
            "created_at_unix_ms": 1,
            "updated_at_unix_ms": 1
        }"#;
        tokio::fs::write(&bad, json).await.expect("write");
        let repo = FileAdrRepository::new(projects);
        let err = repo.list(project.id()).await.unwrap_err();
        assert!(matches!(err, PortError::Repository(_)));
    }
}
