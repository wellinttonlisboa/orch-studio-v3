//! File-backed [`SkillRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::shared::ports::PortError;
use orch_application::skills::ports::SkillRepository;
use orch_domain::{ProjectId, Skill, SkillSlug};

use super::skill_markdown::{parse_skill_markdown, render_skill_markdown};
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const ORCH_DIR: &str = ".orch-v3";
const SKILLS_DIR: &str = "skills";
const SKILL_FILE: &str = "SKILL.md";

/// Markdown skill store under `.orch-v3/skills/<slug>/SKILL.md`.
pub struct FileSkillRepository {
    projects: Arc<dyn orch_application::project::ports::ProjectRepository>,
}

impl FileSkillRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(projects: Arc<dyn orch_application::project::ports::ProjectRepository>) -> Self {
        Self { projects }
    }

    fn skill_relative_path(slug: &SkillSlug) -> String {
        format!("{ORCH_DIR}/{SKILLS_DIR}/{}/{SKILL_FILE}", slug.as_str())
    }

    async fn resolve_skill_path(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        resolve_safe_relative_path(
            Path::new(project.path().as_str()),
            &Self::skill_relative_path(slug),
        )
    }

    async fn resolve_skills_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(Path::new(project.path().as_str()).join(ORCH_DIR).join(SKILLS_DIR))
    }
}

#[async_trait::async_trait]
impl SkillRepository for FileSkillRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Skill>, PortError> {
        let root = self.resolve_skills_root(project_id).await?;
        let mut entries = match tokio::fs::read_dir(&root).await {
            Ok(entries) => entries,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(err) => return Err(PortError::Repository(err.to_string())),
        };
        let mut out = Vec::new();
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Repository(e.to_string()))?
        {
            if !entry.file_type().await.map_err(|e| PortError::Repository(e.to_string()))?.is_dir()
            {
                continue;
            }
            let slug_token = entry.file_name().to_string_lossy().into_owned();
            let slug =
                SkillSlug::new(slug_token).map_err(|e| PortError::Repository(e.to_string()))?;
            if let Some(skill) = self.find_by_slug(project_id, &slug).await? {
                out.push(skill);
            }
        }
        Ok(out)
    }

    async fn find_by_slug(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError> {
        let path = self.resolve_skill_path(project_id, slug).await?;
        if !path.exists() {
            return Ok(None);
        }
        let text = tokio::fs::read_to_string(&path)
            .await
            .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
        let meta =
            tokio::fs::metadata(&path).await.map_err(|e| PortError::Repository(e.to_string()))?;
        let updated_at_unix_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_millis()).ok())
            .unwrap_or(0);
        parse_skill_markdown(slug, &text, updated_at_unix_ms).map(Some)
    }

    async fn save(&self, project_id: &ProjectId, skill: &Skill) -> Result<(), PortError> {
        let path = self.resolve_skill_path(project_id, skill.slug()).await?;
        let rendered = render_skill_markdown(skill);
        atomic_write(&path, rendered.as_bytes()).await
    }

    async fn delete(&self, project_id: &ProjectId, slug: &SkillSlug) -> Result<(), PortError> {
        let path = self.resolve_skill_path(project_id, slug).await?;
        if path.exists() {
            tokio::fs::remove_file(&path)
                .await
                .map_err(|e| PortError::Repository(e.to_string()))?;
        }
        if let Some(parent) = path.parent() {
            let _ = tokio::fs::remove_dir(parent).await;
        }
        Ok(())
    }
}
