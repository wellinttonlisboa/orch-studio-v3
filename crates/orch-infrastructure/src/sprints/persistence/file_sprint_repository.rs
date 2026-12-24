//! File-backed [`SprintRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_application::sprints::ports::SprintRepository;
use orch_domain::sprints::SprintRecord;
use orch_domain::{ProjectId, Sprint, SprintCardLink, SprintId, SprintScope, SprintStatus};
use tracing::warn;

use super::sprint_file_schema::StoredSprint;
use crate::project::persistence::FileProjectRepository;

const ORCH_DIR: &str = ".orch-v3";
const SPRINTS_DIR: &str = "sprints";

pub struct FileSprintRepository {
    projects: Arc<dyn ProjectRepository>,
    config_dir: PathBuf,
}

impl FileSprintRepository {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>, config_dir: PathBuf) -> Self {
        Self { projects, config_dir }
    }

    #[must_use]
    pub fn from_project_repo(projects: Arc<FileProjectRepository>) -> Self {
        let config_dir = projects.config_dir().to_path_buf();
        Self { projects, config_dir }
    }

    fn global_dir(&self) -> PathBuf {
        self.config_dir.join(SPRINTS_DIR)
    }

    fn project_sprints_dir(project_root: &Path) -> PathBuf {
        project_root.join(ORCH_DIR).join(SPRINTS_DIR)
    }

    async fn resolve_sprint_dir(&self, scope: &SprintScope) -> Result<PathBuf, PortError> {
        match scope {
            SprintScope::Global => Ok(self.global_dir()),
            SprintScope::Project(project_id) => {
                let project = self
                    .projects
                    .find_by_id(project_id)
                    .await?
                    .ok_or_else(|| PortError::Repository("project not found".into()))?;
                Ok(Self::project_sprints_dir(Path::new(project.path().as_str())))
            }
        }
    }

    async fn ensure_sprint_dir(&self, scope: &SprintScope) -> Result<PathBuf, PortError> {
        let dir = self.resolve_sprint_dir(scope).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        Ok(dir)
    }

    fn to_stored(sprint: &Sprint) -> StoredSprint {
        let (scope_kind, project_id) = match sprint.scope() {
            SprintScope::Global => ("global".to_owned(), None),
            SprintScope::Project(id) => ("project".to_owned(), Some(id.as_str().to_owned())),
        };
        StoredSprint {
            id: sprint.id().as_str().to_owned(),
            scope_kind,
            project_id,
            name: sprint.name().to_owned(),
            goal: sprint.goal().to_owned(),
            start_date_unix_ms: sprint.start_date_unix_ms(),
            end_date_unix_ms: sprint.end_date_unix_ms(),
            status: sprint.status().as_str().to_owned(),
            linked_card_links: sprint
                .linked_card_links()
                .iter()
                .map(SprintCardLink::as_wire_token)
                .collect(),
            linked_project_ids: sprint
                .linked_project_ids()
                .iter()
                .map(|id| id.as_str().to_owned())
                .collect(),
            created_at_unix_ms: sprint.created_at_unix_ms(),
            updated_at_unix_ms: sprint.updated_at_unix_ms(),
        }
    }

    fn from_stored(row: StoredSprint) -> Result<Sprint, PortError> {
        let scope = match row.scope_kind.as_str() {
            "global" => SprintScope::Global,
            "project" => {
                let raw = row
                    .project_id
                    .ok_or_else(|| PortError::Repository("missing project_id".into()))?;
                SprintScope::Project(
                    ProjectId::new(raw).map_err(|e| PortError::Repository(e.to_string()))?,
                )
            }
            other => return Err(PortError::Repository(format!("unknown scope: {other}"))),
        };
        let id = SprintId::new(row.id).map_err(|e| PortError::Repository(e.to_string()))?;
        let status = SprintStatus::from_str_token(&row.status).ok_or_else(|| {
            PortError::Repository(format!("invalid sprint status: {}", row.status))
        })?;
        let mut links = Vec::new();
        for token in row.linked_card_links {
            match SprintCardLink::parse(&token) {
                Ok(link) => links.push(link),
                Err(err) => warn!(error = %err, "skip invalid card link"),
            }
        }
        let mut project_ids = Vec::new();
        for raw in row.linked_project_ids {
            match ProjectId::new(raw) {
                Ok(id) => project_ids.push(id),
                Err(err) => warn!(error = %err, "skip invalid project link"),
            }
        }
        Sprint::restore(SprintRecord {
            id,
            scope,
            name: row.name,
            goal: row.goal,
            start_date_unix_ms: row.start_date_unix_ms,
            end_date_unix_ms: row.end_date_unix_ms,
            status,
            linked_card_links: links,
            linked_project_ids: project_ids,
            created_at_unix_ms: row.created_at_unix_ms,
            updated_at_unix_ms: row.updated_at_unix_ms,
        })
        .map_err(|e| PortError::Repository(e.to_string()))
    }
}

#[async_trait::async_trait]
impl SprintRepository for FileSprintRepository {
    async fn list_by_scope(&self, scope: &SprintScope) -> Result<Vec<Sprint>, PortError> {
        let dir = self.resolve_sprint_dir(scope).await?;
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(err) => {
                return Err(PortError::Repository(format!("read dir {}: {err}", dir.display())));
            }
        };
        let mut out = Vec::new();
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Repository(e.to_string()))?
        {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let bytes = tokio::fs::read(&path)
                .await
                .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
            let row: StoredSprint = serde_json::from_slice(&bytes)
                .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
            out.push(Self::from_stored(row)?);
        }
        out.sort_by(|a, b| a.name().cmp(b.name()));
        Ok(out)
    }

    async fn find_by_id(
        &self,
        scope: &SprintScope,
        id: &SprintId,
    ) -> Result<Option<Sprint>, PortError> {
        let dir = self.resolve_sprint_dir(scope).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if !path.exists() {
            return Ok(None);
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let row: StoredSprint = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(Some(Self::from_stored(row)?))
    }

    async fn save(&self, sprint: &Sprint) -> Result<(), PortError> {
        let dir = self.ensure_sprint_dir(sprint.scope()).await?;
        let path = dir.join(format!("{}.json", sprint.id().as_str()));
        let row = Self::to_stored(sprint);
        let bytes = serde_json::to_vec_pretty(&row)
            .map_err(|e| PortError::Repository(format!("encode sprint: {e}")))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
    }

    async fn delete(&self, scope: &SprintScope, id: &SprintId) -> Result<(), PortError> {
        let dir = self.resolve_sprint_dir(scope).await?;
        let path = dir.join(format!("{}.json", id.as_str()));
        if path.exists() {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| PortError::Repository(format!("delete {}: {e}", path.display())))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{DisplayName, Project, ProjectPath, SprintScope};

    use super::*;
    use crate::project::persistence::FileProjectRepository;

    #[tokio::test]
    async fn sprint_roundtrip_project_scope() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = FileProjectRepository::with_config_dir(config.clone());
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save project");
        let projects = Arc::new(projects);
        let repo = FileSprintRepository::new(projects, config);
        let sprint = Sprint::new(
            SprintId::new("sp-1").expect("id"),
            SprintScope::Project(project.id().clone()),
            "Sprint A",
            "Goal",
            1,
            None,
            1,
        )
        .expect("sprint");
        repo.save(&sprint).await.expect("save");
        let listed =
            repo.list_by_scope(&SprintScope::Project(project.id().clone())).await.expect("list");
        assert_eq!(listed.len(), 1);
    }

    #[tokio::test]
    async fn list_returns_empty_when_storage_dir_missing() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let projects = Arc::new(FileProjectRepository::with_config_dir(config.clone()));
        let repo = FileSprintRepository::new(projects, config);
        let listed = repo.list_by_scope(&SprintScope::Global).await.expect("list");
        assert_eq!(listed.len(), 0);
    }

    #[tokio::test]
    async fn corrupt_status_token_fails_list() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        tokio::fs::create_dir_all(config.join(SPRINTS_DIR)).await.expect("mkdir");
        let bad = config.join(SPRINTS_DIR).join("sp-bad.json");
        let json = r#"{
            "id": "sp-bad",
            "scope_kind": "global",
            "project_id": null,
            "name": "Bad",
            "goal": "",
            "start_date_unix_ms": 1,
            "end_date_unix_ms": null,
            "status": "not-a-status",
            "linked_card_links": [],
            "linked_project_ids": [],
            "created_at_unix_ms": 1,
            "updated_at_unix_ms": 1
        }"#;
        tokio::fs::write(&bad, json).await.expect("write");
        let projects = Arc::new(FileProjectRepository::with_config_dir(config.clone()));
        let repo = FileSprintRepository::new(projects, config);
        let err = repo.list_by_scope(&SprintScope::Global).await.unwrap_err();
        assert!(matches!(err, PortError::Repository(_)));
    }
}
