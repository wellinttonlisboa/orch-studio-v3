//! File-backed [`SkillRepository`].

use std::path::PathBuf;
use std::sync::Arc;

use application::shared::ports::PortError;
use application::skills::ports::SkillRepository;
use domain::{PROJECT_DIR, ProjectId, Skill, SkillCatalog, SkillOrigin, SkillSlug};

use super::skill_folder::{SkillFolder, find_skill, list_skills};
use super::skill_markdown::render_skill_markdown;
use crate::shared::safe_project_path::{atomic_write, resolve_safe_relative_path};

const SKILLS_DIR: &str = "skills";
const SKILL_FILE: &str = "SKILL.md";

/// Skills in `.code/skills/<slug>/SKILL.md`, and the ones of other tools, only to read.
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

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self.projects.find_by_id(project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        Ok(PathBuf::from(project.path().as_str()))
    }

    async fn resolve_skill_path(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<PathBuf, PortError> {
        let root = self.project_root(project_id).await?;
        resolve_safe_relative_path(&root, &Self::skill_relative_path(slug))
    }

    async fn folders(&self, project_id: &ProjectId) -> Result<Vec<SkillFolder>, PortError> {
        let root = self.project_root(project_id).await?;
        let own = format!("{PROJECT_DIR}/{SKILLS_DIR}");
        let folder = |relative: &str, origin| SkillFolder::of_project(&root, relative, origin);
        Ok(vec![
            folder(&own, SkillOrigin::CodeStudio),
            folder(".claude/skills", SkillOrigin::ClaudeCode),
            folder(".agents/skills", SkillOrigin::Agents),
            folder(".codex/skills", SkillOrigin::Codex),
        ])
    }
}

#[async_trait::async_trait]
impl SkillRepository for FileSkillRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<SkillCatalog, PortError> {
        let folders = self.folders(project_id).await?;
        list_skills(move || folders).await
    }

    async fn find_by_slug(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError> {
        let folders = self.folders(project_id).await?;
        find_skill(move || folders, slug.clone()).await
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
    use domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;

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

    async fn write(folder: PathBuf, content: &[u8]) {
        tokio::fs::create_dir_all(&folder).await.expect("dir");
        tokio::fs::write(folder.join(SKILL_FILE), content).await.expect("write");
    }

    #[tokio::test]
    async fn the_folders_of_other_tools_are_read_after_ours() {
        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let root = dir.path().join("ws");
        for (folder, body) in [
            (".code/skills/one", "ours"),
            (".claude/skills/one", "claude"),
            (".claude/skills/two", "claude"),
            (".agents/skills/two", "agents"),
            (".agents/skills/three", "agents"),
            (".codex/skills/four", "codex"),
        ] {
            write(root.join(folder), body.as_bytes()).await;
        }
        write(root.join(".codex/skills/binary"), b"\xff\xfe").await;
        let found = FileSkillRepository::new(projects).list(project.id()).await.expect("list");
        let told: Vec<_> =
            found.skills.iter().map(|own| (own.slug().as_str(), own.body_markdown())).collect();
        assert_eq!(
            told,
            [("one", "ours"), ("two", "claude"), ("three", "agents"), ("four", "codex")]
        );
        assert_eq!(found.unreadable.len(), 1);
        assert_eq!(found.unreadable[0].place, ".codex/skills/binary");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn a_link_may_not_lead_out_of_the_project() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let root = dir.path().join("ws");
        let outside = dir.path().join("outside");
        write(outside.join("stolen"), b"Not of the project").await;
        write(root.join(".agents/skills/shared"), b"Of the project").await;
        for (folder, target) in [(".code", &outside), (".claude", &root.join(".agents/skills"))] {
            tokio::fs::create_dir_all(root.join(folder)).await.expect("folder");
            symlink(target, root.join(folder).join(SKILLS_DIR)).expect("symlink");
        }
        let repository = FileSkillRepository::new(projects);
        let found = repository.list(project.id()).await.expect("list");
        let names: Vec<_> = found.skills.iter().map(|own| own.slug().as_str()).collect();
        assert_eq!(names, ["shared"]);
        assert_eq!(found.unreadable[0].place, ".code/skills/stolen");
        let slug = SkillSlug::new("stolen").expect("slug");
        repository.find_by_slug(project.id(), &slug).await.expect_err("outside");
        repository.delete(project.id(), &slug).await.expect_err("outside");
    }
}
