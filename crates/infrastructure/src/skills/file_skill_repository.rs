//! File-backed [`SkillRepository`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::shared::ports::PortError;
use application::skills::ports::SkillRepository;
use domain::{PROJECT_DIR, ProjectId, Skill, SkillSlug};
use tracing::warn;

use super::skill_markdown::{SKILLS_RELATIVE_DIR, parse_skill_markdown, render_skill_markdown};
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const SKILLS_DIR: &str = "skills";
const SKILL_FILE: &str = "SKILL.md";

/// Markdown skill store under `.code/skills/<slug>/SKILL.md`.
pub struct FileSkillRepository {
    projects: Arc<dyn application::project::ports::ProjectRepository>,
}

impl FileSkillRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(projects: Arc<dyn application::project::ports::ProjectRepository>) -> Self {
        Self { projects }
    }

    fn skill_relative_path(slug: &SkillSlug) -> String {
        format!("{PROJECT_DIR}/{SKILLS_DIR}/{}/{SKILL_FILE}", slug.as_str())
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
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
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
            .ok_or_else(|| PortError::missing("project.not_found", ""))?;
        resolve_safe_relative_path(Path::new(project.path().as_str()), SKILLS_RELATIVE_DIR)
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
            let Ok(slug) = SkillSlug::new(slug_token) else {
                continue;
            };
            match self.find_by_slug(project_id, &slug).await {
                Ok(skill) => out.extend(skill),
                Err(error) => warn!(skill = slug.as_str(), %error, "skip unreadable skill"),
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

#[cfg(test)]
mod tests {
    use application::project::ports::ProjectRepository;
    use domain::{DisplayName, Project, ProjectId, ProjectPath, Skill};

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;
    use crate::skills::skill_markdown::render_skill_markdown;

    async fn demo_project(dir: &tempfile::TempDir) -> (Arc<SqliteProjectRepository>, Project) {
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
        (projects, project)
    }

    #[tokio::test]
    async fn list_skips_directories_with_invalid_slug_names() {
        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let root = dir.path().join("ws").join(PROJECT_DIR).join(SKILLS_DIR);
        tokio::fs::create_dir_all(root.join("valid-skill")).await.expect("valid dir");
        tokio::fs::create_dir_all(root.join("INVALID_SLUG")).await.expect("bad dir");
        let skill = Skill::new(
            SkillSlug::new("valid-skill").expect("slug"),
            String::from("Valid"),
            String::new(),
            String::from("body"),
            vec![],
            0,
        )
        .expect("skill");
        let skill_path = root.join("valid-skill").join(SKILL_FILE);
        tokio::fs::write(&skill_path, render_skill_markdown(&skill)).await.expect("write");
        let repo = FileSkillRepository::new(projects);
        let list = repo.list(project.id()).await.expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].slug().as_str(), "valid-skill");
    }

    #[tokio::test]
    async fn a_skill_that_cannot_be_read_does_not_hide_the_others() {
        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let root = dir.path().join("ws").join(PROJECT_DIR).join(SKILLS_DIR);
        for (name, content) in [("binary", &b"\xff\xfe"[..]), ("plain", b"Body")] {
            tokio::fs::create_dir_all(root.join(name)).await.expect("dir");
            tokio::fs::write(root.join(name).join(SKILL_FILE), content).await.expect("write");
        }
        let list = FileSkillRepository::new(projects).list(project.id()).await.expect("list");
        assert_eq!(list.iter().map(|s| s.slug().as_str()).collect::<Vec<_>>(), ["plain"]);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn list_rejects_symlinked_skills_root() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let ws = dir.path().join("ws");
        let own_dir = ws.join(PROJECT_DIR);
        tokio::fs::create_dir_all(&own_dir).await.expect("folder");
        let outside = dir.path().join("outside-skills");
        tokio::fs::create_dir_all(&outside).await.expect("outside");
        symlink(&outside, own_dir.join(SKILLS_DIR)).expect("symlink");
        let repo = FileSkillRepository::new(projects);
        let err = repo.list(project.id()).await.expect_err("symlink");
        assert!(matches!(err, PortError::Validation(_)));
    }
}
