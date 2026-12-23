//! File-backed [`ProjectAgentDefaultsRepository`].

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::settings::ports::ProjectAgentDefaultsRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKindSlug, ProjectAgentDefaults, ProjectId, WorkflowStage};

use super::settings_file_schema::StoredProjectSettings;
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const RELATIVE_SETTINGS: &str = ".orch-v3/settings.json";

/// Persists per-project agent defaults under `.orch-v3/settings.json`.
pub struct FileProjectAgentDefaultsRepository {
    projects: Arc<dyn ProjectRepository>,
}

impl FileProjectAgentDefaultsRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn resolve_path(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(Path::new(project.path().as_str()), RELATIVE_SETTINGS)
    }

    fn from_stored(raw: StoredProjectSettings) -> Result<ProjectAgentDefaults, PortError> {
        let project_default = optional_slug(raw.project_agent_kind)?;
        let mut stage_overrides = BTreeMap::new();
        for (stage_token, slug) in raw.stage_agent_kinds {
            let stage = WorkflowStage::from_str_token(&stage_token)
                .map_err(|e| PortError::Repository(e.to_string()))?;
            let kind =
                AgentKindSlug::new(slug).map_err(|e| PortError::Repository(e.to_string()))?;
            stage_overrides.insert(stage, kind);
        }
        Ok(ProjectAgentDefaults::restore(project_default, stage_overrides))
    }
}

fn optional_slug(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => {
            AgentKindSlug::new(value).map(Some).map_err(|e| PortError::Repository(e.to_string()))
        }
    }
}

#[async_trait::async_trait]
impl ProjectAgentDefaultsRepository for FileProjectAgentDefaultsRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<ProjectAgentDefaults, PortError> {
        let path = self.resolve_path(project_id).await?;
        if !path.exists() {
            return Ok(ProjectAgentDefaults::empty());
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let raw: StoredProjectSettings = serde_json::from_slice(&bytes)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Self::from_stored(raw)
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        defaults: &ProjectAgentDefaults,
    ) -> Result<(), PortError> {
        let path = self.resolve_path(project_id).await?;
        let mut stage_agent_kinds = BTreeMap::new();
        for (stage, slug) in defaults.stage_overrides() {
            stage_agent_kinds.insert(stage.as_str().to_owned(), slug.as_str().to_owned());
        }
        let raw = StoredProjectSettings {
            project_agent_kind: defaults.project_default().map(|s| s.as_str().to_owned()),
            stage_agent_kinds,
        };
        let bytes = serde_json::to_vec_pretty(&raw)
            .map_err(|e| PortError::Repository(format!("encode settings: {e}")))?;
        atomic_write(&path, &bytes).await
    }
}
