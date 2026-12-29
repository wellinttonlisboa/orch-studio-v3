//! File-backed [`SkillRepository`].

use std::path::PathBuf;
use std::sync::Arc;

use application::shared::ports::PortError;
use application::skills::ports::SkillRepository;
use domain::{
    PROJECT_DIR, PluginsOff, ProjectId, Skill, SkillCatalog, SkillOrigin, SkillPlace, SkillSlug,
};

use super::claude_plugins::{plugins_off, project_claude_plugins};
use super::own_skill::{delete_own_skill, save_own_skill};
use super::skill_folder::{SKILL_FILE, SkillFolder, find_skill, in_background, list_skills};
use crate::shared::safe_project_path::resolve_safe_relative_path;

const SKILLS_DIR: &str = "skills";

/// Skills in `.code/skills/<slug>/SKILL.md`, and the ones of other tools, only to read.
pub struct FileSkillRepository {
    projects: Arc<dyn application::project::ports::ProjectRepository>,
    /// Folder of Claude Code of the person, where the plugins of every project are.
    claude_code: Option<PathBuf>,
}

impl FileSkillRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(
        projects: Arc<dyn application::project::ports::ProjectRepository>,
        claude_code: Option<PathBuf>,
    ) -> Self {
        Self { projects, claude_code }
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

    async fn folders(
        &self,
        project_id: &ProjectId,
    ) -> Result<impl FnOnce() -> Vec<SkillFolder> + Send + 'static, PortError> {
        let root = self.project_root(project_id).await?;
        let claude = self.claude_code.clone();
        Ok(move || {
            let own = format!("{PROJECT_DIR}/{SKILLS_DIR}");
            let folder = |relative: &str, origin| SkillFolder::of_project(&root, relative, origin);
            let mut folders = vec![
                folder(&own, SkillOrigin::CodeStudio),
                folder(".claude/skills", SkillOrigin::ClaudeCode),
                folder(".agents/skills", SkillOrigin::Agents),
                folder(".codex/skills", SkillOrigin::Codex),
            ];
            folders.extend(claude.map_or_default(|claude| project_claude_plugins(&claude, &root)));
            folders
        })
    }
}

#[async_trait::async_trait]
impl SkillRepository for FileSkillRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<SkillCatalog, PortError> {
        let folders = self.folders(project_id).await?;
        list_skills(folders).await
    }

    async fn find_by_slug(
        &self,
        project_id: &ProjectId,
        slug: &SkillSlug,
    ) -> Result<Option<Skill>, PortError> {
        let folders = self.folders(project_id).await?;
        find_skill(folders, slug.clone()).await
    }

    async fn plugins_off(&self, project_id: &ProjectId) -> Result<PluginsOff, PortError> {
        let root = self.project_root(project_id).await?;
        in_background(move || Ok(plugins_off(&root))).await
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        skill: &Skill,
        replaces: Option<&SkillPlace>,
    ) -> Result<(), PortError> {
        let path = self.resolve_skill_path(project_id, skill.slug()).await?;
        save_own_skill(&path, skill, replaces).await
    }

    async fn delete(&self, project_id: &ProjectId, slug: &SkillSlug) -> Result<bool, PortError> {
        let path = self.resolve_skill_path(project_id, slug).await?;
        delete_own_skill(&path).await
    }
}

#[cfg(test)]
mod tests {
    use application::project::ports::ProjectRepository;
    use application::skills::SkillReader;
    use application::skills::ports::GlobalSkillRepository;
    use domain::{DisplayName, Project, ProjectId, ProjectPath};

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;
    use crate::skills::{FileGlobalSkillRepository, PersonSkills};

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
        let found =
            FileSkillRepository::new(projects, None).list(project.id()).await.expect("list");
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
        let repository = FileSkillRepository::new(projects, None);
        let found = repository.list(project.id()).await.expect("list");
        let names: Vec<_> = found.skills.iter().map(|own| own.slug().as_str()).collect();
        assert_eq!(names, ["shared"]);
        assert_eq!(found.unreadable[0].place, ".code/skills/stolen");
        let slug = SkillSlug::new("stolen").expect("slug");
        repository.find_by_slug(project.id(), &slug).await.expect_err("outside");
        repository.delete(project.id(), &slug).await.expect_err("outside");
    }

    #[tokio::test]
    async fn plugins_that_are_on_for_the_project_bring_their_skills() {
        let dir = tempfile::tempdir().expect("temp");
        let (projects, project) = demo_project(&dir).await;
        let (root, claude) = (dir.path().join("ws"), dir.path().join("claude"));
        let mut plugins = serde_json::Map::new();
        for (name, scope, path) in [
            ("here", "project", Some(root.clone())),
            ("everywhere", "user", None),
            ("elsewhere", "project", Some(dir.path().join("other"))),
            ("off", "local", Some(root.clone())),
            ("unnamed", "user", None),
        ] {
            let folder = claude.join("plugins/cache").join(name);
            write(folder.join("skills/open"), b"Body").await;
            let told = serde_json::json!([
                { "scope": scope, "projectPath": path, "installPath": folder }
            ]);
            plugins.insert(format!("{name}@mk"), told);
        }
        let installed = serde_json::json!({ "plugins": plugins }).to_string();
        std::fs::write(claude.join("plugins/installed_plugins.json"), installed).expect("file");
        std::fs::create_dir_all(root.join(".claude")).expect("dir");
        let shared = r#"{ "enabledPlugins": {
            "here@mk": true, "everywhere@mk": true, "elsewhere@mk": true, "off@mk": true } }"#;
        std::fs::write(root.join(".claude/settings.json"), shared).expect("file");
        let local = r#"{ "enabledPlugins": { "off@mk": false } }"#;
        std::fs::write(root.join(".claude/settings.local.json"), local).expect("file");

        let repository = FileSkillRepository::new(projects, Some(claude.clone()));
        let found = repository.list(project.id()).await.expect("list");
        let names: Vec<_> = found.skills.iter().map(|own| own.slug().as_str()).collect();
        assert_eq!(names, ["everywhere-open", "here-open"]);

        // What a project turns off does not come from the computer either.
        let person = claude.join("settings.json");
        std::fs::write(
            person,
            r#"{ "enabledPlugins": { "unnamed@mk": true, "everywhere@mk": true } }"#,
        )
        .expect("file");
        let local = r#"{ "enabledPlugins": { "everywhere@mk": false } }"#;
        std::fs::write(root.join(".claude/settings.local.json"), local).expect("file");
        let others = PersonSkills { claude_code: Some(claude), ..PersonSkills::default() };
        let global = FileGlobalSkillRepository::new(&dir.path().join("cfg"), others);
        let reader = SkillReader { project: &repository, global: &global };
        let picked = async |name: &str| reader.picked(project.id(), &[name.to_owned()]).await;
        assert_eq!(picked("unnamed-open").await.expect("skill").len(), 1);
        let codes = [picked("everywhere-open").await, picked("nothing").await]
            .map(|skills| skills.expect_err("refused").message().0.to_owned());
        assert_eq!(codes, ["agent.skill_plugin_off", "agent.skill_not_found"]);
        let found = global.list(&PluginsOff::default()).await.expect("list");
        assert_eq!(found.skills.len(), 2);
    }
}
