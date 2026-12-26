//! TOML [`ProjectAgentOverrideStore`].

use std::path::Path;
use std::sync::Arc;

use orch_application::agent_profile::ports::ProjectAgentOverrideStore;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::agent::AgentError;
use orch_domain::{
    AgentKindSlug, AgentProfileSlug, ModelId, PermissionCeiling, ProjectAgentOverride, ProjectId,
    ReasoningEffort, StageBinding,
};

use super::agent_override_toml_schema::StoredAgentOverride;
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const AGENTS_DIR: &str = "agents";

/// File-backed per-project agent overrides.
pub struct TomlProjectAgentOverrideStore {
    projects: Arc<dyn ProjectRepository>,
}

impl TomlProjectAgentOverrideStore {
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn agents_dir(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(
            Path::new(project.path().as_str()),
            &format!("{ORCH_DIR}/{AGENTS_DIR}"),
        )
    }

    fn override_path(dir: &Path, slug: &AgentProfileSlug) -> Result<std::path::PathBuf, PortError> {
        let file_name = format!("{}.toml", slug.as_str());
        resolve_safe_relative_path(dir, &file_name)
    }

    fn from_stored(
        slug: AgentProfileSlug,
        raw: StoredAgentOverride,
    ) -> Result<ProjectAgentOverride, PortError> {
        let provider_id = optional_slug(raw.provider_id)?;
        let model_id = optional_model(raw.model_id)?;
        let reasoning = optional_reasoning(raw.reasoning_effort)?;
        let ceiling = optional_ceiling(raw.permission_ceiling)?;
        let stages = optional_stages(raw.stage_bindings)?;
        Ok(ProjectAgentOverride {
            slug,
            provider_id,
            model_id,
            reasoning_effort: reasoning,
            permission_ceiling: ceiling,
            stage_bindings: stages,
            skill_ids: raw.skill_ids,
            allowed_mcp_servers: raw.allowed_mcp_servers,
            system_instructions: raw.system_instructions,
        })
    }

    fn to_stored(override_doc: &ProjectAgentOverride) -> StoredAgentOverride {
        StoredAgentOverride {
            provider_id: override_doc.provider_id().map(|s| s.as_str().to_owned()),
            model_id: override_doc.model_id().map(|m| m.as_str().to_owned()),
            reasoning_effort: override_doc.reasoning_effort().map(|r| r.as_str().to_owned()),
            permission_ceiling: override_doc.permission_ceiling().map(|p| p.as_str().to_owned()),
            stage_bindings: override_doc
                .stage_bindings()
                .map(|stages| stages.iter().map(|s| s.as_str().to_owned()).collect()),
            skill_ids: override_doc.skill_ids().map(<[String]>::to_vec),
            allowed_mcp_servers: override_doc.allowed_mcp_servers().map(<[String]>::to_vec),
            system_instructions: override_doc.system_instructions().map(ToOwned::to_owned),
        }
    }
}

fn optional_slug(raw: Option<String>) -> Result<Option<AgentKindSlug>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => AgentKindSlug::new(value).map(Some).map_err(map_agent_slug),
    }
}

fn optional_model(raw: Option<String>) -> Result<Option<ModelId>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => {
            ModelId::new(value).map(Some).map_err(|e| PortError::Repository(e.to_string()))
        }
    }
}

fn optional_reasoning(raw: Option<String>) -> Result<Option<ReasoningEffort>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => ReasoningEffort::from_str_token(&value)
            .map(Some)
            .map_err(|e| PortError::Repository(e.to_string())),
    }
}

fn optional_ceiling(raw: Option<String>) -> Result<Option<PermissionCeiling>, PortError> {
    match raw {
        None => Ok(None),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => PermissionCeiling::from_str_token(&value)
            .map(Some)
            .map_err(|e| PortError::Repository(e.to_string())),
    }
}

fn map_agent_slug(err: AgentError) -> PortError {
    PortError::Repository(err.to_string())
}

fn optional_stages(raw: Option<Vec<String>>) -> Result<Option<Vec<StageBinding>>, PortError> {
    match raw {
        None => Ok(None),
        Some(tokens) if tokens.is_empty() => Ok(None),
        Some(tokens) => {
            let mut out = Vec::with_capacity(tokens.len());
            for token in tokens {
                out.push(
                    StageBinding::from_str_token(&token)
                        .map_err(|e| PortError::Repository(e.to_string()))?,
                );
            }
            Ok(Some(out))
        }
    }
}

#[async_trait::async_trait]
impl ProjectAgentOverrideStore for TomlProjectAgentOverrideStore {
    async fn list_override_slugs(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentProfileSlug>, PortError> {
        let dir = self.agents_dir(project_id).await?;
        if !tokio::fs::try_exists(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("stat {}: {e}", dir.display())))?
        {
            return Ok(Vec::new());
        }
        let mut slugs = Vec::new();
        let mut entries = tokio::fs::read_dir(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("read dir {}: {e}", dir.display())))?;
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(|e| PortError::Repository(format!("dir entry: {e}")))?
        {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if let Some(stem) = name.strip_suffix(".toml")
                && let Ok(slug) = AgentProfileSlug::new(stem)
            {
                slugs.push(slug);
            }
        }
        slugs.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        Ok(slugs)
    }

    async fn load_override(
        &self,
        project_id: &ProjectId,
        slug: &AgentProfileSlug,
    ) -> Result<Option<ProjectAgentOverride>, PortError> {
        let dir = self.agents_dir(project_id).await?;
        let path = Self::override_path(&dir, slug)?;
        if !tokio::fs::try_exists(&path)
            .await
            .map_err(|e| PortError::Repository(format!("stat {}: {e}", path.display())))?
        {
            return Ok(None);
        }
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let text = std::str::from_utf8(&bytes)
            .map_err(|e| PortError::Repository(format!("utf8 {}: {e}", path.display())))?;
        let raw: StoredAgentOverride = toml::from_str(text)
            .map_err(|e| PortError::Repository(format!("parse {}: {e}", path.display())))?;
        Ok(Some(Self::from_stored(slug.clone(), raw)?))
    }

    async fn save_override(
        &self,
        project_id: &ProjectId,
        override_doc: &ProjectAgentOverride,
    ) -> Result<(), PortError> {
        let dir = self.agents_dir(project_id).await?;
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
        let path = Self::override_path(&dir, override_doc.slug())?;
        let stored = Self::to_stored(override_doc);
        let body = toml::to_string_pretty(&stored)
            .map_err(|e| PortError::Repository(format!("encode override: {e}")))?;
        atomic_write(&path, body.as_bytes()).await
    }

    async fn clear_override(
        &self,
        project_id: &ProjectId,
        slug: &AgentProfileSlug,
    ) -> Result<(), PortError> {
        let dir = self.agents_dir(project_id).await?;
        let path = Self::override_path(&dir, slug)?;
        if tokio::fs::try_exists(&path)
            .await
            .map_err(|e| PortError::Repository(format!("stat {}: {e}", path.display())))?
        {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| PortError::Repository(format!("remove {}: {e}", path.display())))?;
        }
        Ok(())
    }
}
