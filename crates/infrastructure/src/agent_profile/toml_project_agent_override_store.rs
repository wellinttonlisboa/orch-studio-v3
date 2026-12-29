//! TOML [`ProjectAgentOverrideStore`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::agent_profile::ports::ProjectAgentOverrideStore;
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::agent::AgentError;
use domain::{
    AgentKindSlug, AgentProfileSlug, CardStage, ModelId, PROJECT_DIR, PermissionCeiling,
    ProjectAgentOverride, ProjectId, ReasoningEffort,
};

use super::agent_override_toml_schema::StoredAgentOverride;
use crate::shared::safe_project_path::{atomic_write, path_is_symlink, resolve_safe_relative_path};
use crate::shared::stored_stage::stored_work_stage;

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

    async fn canonical_project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let own_dir = resolve_safe_relative_path(Path::new(project.path().as_str()), PROJECT_DIR)?;
        own_dir
            .parent()
            .ok_or_else(|| PortError::Io("missing project root parent".into()))
            .map(std::path::Path::to_path_buf)
    }

    fn agents_relative() -> String {
        format!("{PROJECT_DIR}/{AGENTS_DIR}")
    }

    fn agents_dir(root: &Path) -> Result<PathBuf, PortError> {
        resolve_safe_relative_path(root, &Self::agents_relative())
    }

    fn override_path(root: &Path, slug: &AgentProfileSlug) -> Result<PathBuf, PortError> {
        let relative = format!("{}/{AGENTS_DIR}/{}.toml", PROJECT_DIR, slug.as_str());
        resolve_safe_relative_path(root, &relative)
    }

    async fn refuse_symlink(path: &Path) -> Result<(), PortError> {
        match tokio::fs::symlink_metadata(path).await {
            Ok(meta) if meta.file_type().is_symlink() => {
                Err(PortError::invalid("file.unsafe_path", path.display().to_string()))
            }
            Ok(_) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(PortError::Io(format!("stat {}: {error}", path.display()))),
        }
    }

    async fn ensure_agents_dir(root: &Path) -> Result<PathBuf, PortError> {
        let own_dir = resolve_safe_relative_path(root, PROJECT_DIR)?;
        let agents = Self::agents_dir(root)?;
        Self::refuse_symlink(&own_dir).await?;
        Self::refuse_symlink(&agents).await?;
        if path_is_symlink(&own_dir) {
            return Err(PortError::invalid("file.unsafe_path", own_dir.display().to_string()));
        }
        tokio::fs::create_dir_all(&agents)
            .await
            .map_err(|error| PortError::Io(format!("mkdir {}: {error}", agents.display())))?;
        Ok(agents)
    }

    async fn agents_dir_exists(root: &Path) -> Result<bool, PortError> {
        let agents = Self::agents_dir(root)?;
        match tokio::fs::symlink_metadata(&agents).await {
            Ok(meta) if meta.file_type().is_symlink() => {
                Err(PortError::invalid("file.unsafe_path", agents.display().to_string()))
            }
            Ok(_) => Ok(true),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
            Err(error) => Err(PortError::Io(format!("stat {}: {error}", agents.display()))),
        }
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

fn optional_stages(raw: Option<Vec<String>>) -> Result<Option<Vec<CardStage>>, PortError> {
    match raw {
        None => Ok(None),
        Some(tokens) if tokens.is_empty() => Ok(None),
        Some(tokens) => {
            let mut out = Vec::with_capacity(tokens.len());
            for token in tokens {
                let stage = stored_work_stage(&token)
                    .ok_or_else(|| PortError::Repository(format!("invalid stage: {token}")))?;
                if !out.contains(&stage) {
                    out.push(stage);
                }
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
        let root = self.canonical_project_root(project_id).await?;
        if !Self::agents_dir_exists(&root).await? {
            return Ok(Vec::new());
        }
        let dir = Self::agents_dir(&root)?;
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
        let root = self.canonical_project_root(project_id).await?;
        if !Self::agents_dir_exists(&root).await? {
            return Ok(None);
        }
        let path = Self::override_path(&root, slug)?;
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
        let root = self.canonical_project_root(project_id).await?;
        Self::ensure_agents_dir(&root).await?;
        let path = Self::override_path(&root, override_doc.slug())?;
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
        let root = self.canonical_project_root(project_id).await?;
        if !Self::agents_dir_exists(&root).await? {
            return Ok(());
        }
        let path = Self::override_path(&root, slug)?;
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
