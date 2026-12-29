//! File-backed [`GlobalSkillRepository`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use application::skills::ports::GlobalSkillRepository;
use domain::{Skill, SkillCatalog, SkillOrigin, SkillSlug};

use super::person_skills::PersonSkills;
use super::skill_folder::{SkillFolder, find_skill, list_skills};
use super::skill_markdown::render_skill_markdown;
use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

const SKILL_FILE: &str = "SKILL.md";

/// Skills in `<config_dir>/skills/<slug>/SKILL.md`, and the ones of other tools, only to read.
#[derive(Debug)]
pub struct FileGlobalSkillRepository {
    root: PathBuf,
    others: PersonSkills,
}

impl FileGlobalSkillRepository {
    /// Creates the repository in the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path, others: PersonSkills) -> Self {
        Self { root: config_dir.join("skills"), others }
    }

    fn folders(&self) -> impl FnOnce() -> Vec<SkillFolder> + Send + 'static {
        let own = SkillFolder::of_person(self.root.clone(), SkillOrigin::CodeStudio);
        let others = self.others.clone();
        move || std::iter::once(own).chain(others.folders()).collect()
    }

    fn skill_path(&self, slug: &SkillSlug) -> PathBuf {
        self.root.join(slug.as_str()).join(SKILL_FILE)
    }
}

#[async_trait::async_trait]
impl GlobalSkillRepository for FileGlobalSkillRepository {
    async fn list(&self) -> Result<SkillCatalog, PortError> {
        list_skills(self.folders()).await
    }

    async fn find_by_slug(&self, slug: &SkillSlug) -> Result<Option<Skill>, PortError> {
        find_skill(self.folders(), slug.clone()).await
    }

    async fn save(&self, skill: &Skill) -> Result<(), PortError> {
        let path = self.skill_path(skill.slug());
        let rendered = render_skill_markdown(skill);
        atomic_write(&path, rendered.as_bytes()).await
    }

    async fn delete(&self, slug: &SkillSlug) -> Result<(), PortError> {
        let path = self.skill_path(slug);
        guard_persistence_file_path(&path, "global skill")?;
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
    use domain::SkillProblem;

    use super::*;

    fn write(folder: &Path, name: &str, content: &[u8]) {
        std::fs::create_dir_all(folder.join(name)).expect("dir");
        std::fs::write(folder.join(name).join(SKILL_FILE), content).expect("write");
    }

    #[tokio::test]
    async fn the_first_folder_wins_and_what_cannot_be_read_is_told() {
        let dir = tempfile::tempdir().expect("temp");
        let (own, claude) = (dir.path().join("skills"), dir.path().join("claude/skills"));
        write(&own, "both", b"Ours");
        write(&own, "binary", b"\xff\xfe");
        write(&claude, "both", b"Theirs");
        write(&claude, "binary", b"Readable, but not the one in use");
        write(&claude, "alone", b"Theirs");
        write(&claude, "Bad_Name", b"Theirs");
        write(&claude, ".system", b"Of the tool");
        std::fs::create_dir_all(claude.join("Not_A_Skill")).expect("dir");
        let others = PersonSkills {
            claude_code: Some(dir.path().join("claude")),
            ..PersonSkills::default()
        };
        let repository = FileGlobalSkillRepository::new(dir.path(), others);

        let found = repository.list().await.expect("list");
        let told: Vec<_> = found
            .skills
            .iter()
            .map(|own| (own.slug().as_str(), own.body_markdown(), own.origin()))
            .collect();
        assert_eq!(
            told,
            [
                ("both", "Ours", SkillOrigin::CodeStudio),
                ("alone", "Theirs", SkillOrigin::ClaudeCode)
            ]
        );
        let place = |folder: &Path, name: &str| format!("{}/{name}", folder.display());
        let told: Vec<_> =
            found.unreadable.into_iter().map(|own| (own.place, own.problem)).collect();
        assert_eq!(
            told,
            [
                (place(&own, "binary"), SkillProblem::Unreadable),
                (place(&claude, "Bad_Name"), SkillProblem::InvalidFolder)
            ]
        );
        let binary = SkillSlug::new("binary").expect("slug");
        let error = repository.find_by_slug(&binary).await.expect_err("unreadable");
        assert_eq!(error.message().0, "skill.unreadable");
    }

    #[tokio::test]
    async fn a_skill_of_another_tool_is_never_written() {
        let dir = tempfile::tempdir().expect("temp");
        let claude = dir.path().join("claude/skills");
        write(&claude, "style", b"Theirs");
        let others = PersonSkills {
            claude_code: Some(dir.path().join("claude")),
            ..PersonSkills::default()
        };
        let repository = FileGlobalSkillRepository::new(dir.path(), others);
        let slug = SkillSlug::new("style").expect("slug");
        let changed = Skill::new(slug.clone(), "Style", "", "Changed", vec![], 0).expect("skill");

        repository.save(&changed).await.expect("save");
        let body = async || {
            let found = repository.find_by_slug(&slug).await.expect("find");
            found.expect("skill").body_markdown().to_owned()
        };
        assert_eq!(body().await, "Changed");
        repository.delete(&slug).await.expect("delete");
        repository.delete(&slug).await.expect("nothing of ours is left");
        assert_eq!(body().await, "Theirs");
    }

    #[tokio::test]
    async fn plugins_that_are_on_bring_their_skills() {
        let dir = tempfile::tempdir().expect("temp");
        let (claude, codex) = (dir.path().join("claude"), dir.path().join("codex"));
        let cache = claude.join("plugins/cache");
        for skill in ["pdf/skills/open", "pdf/more/extra", "docs/skills/docx", "docs/skills/art"] {
            let (folder, name) = skill.rsplit_once('/').expect("name");
            write(&cache.join(folder), name, b"Body");
        }
        write(&cache.join("off/skills"), "hidden", b"Body");
        write(&codex.join("plugins/cache/mk/pdf/1.0.0/skills"), "sign", b"Body");
        std::fs::write(cache.join("pdf/skills/open/form.md"), "More").expect("file");
        std::fs::create_dir_all(cache.join("pdf/.claude-plugin")).expect("dir");
        let manifest = r#"{ "name": "pdf", "skills": ["./more"] }"#;
        std::fs::write(cache.join("pdf/.claude-plugin/plugin.json"), manifest).expect("file");
        let installed = |name: &str, told: serde_json::Value| {
            serde_json::json!([
                { "scope": "user", "installPath": cache.join(name), "entryDeclarations": told }
            ])
        };
        let listed = serde_json::json!({ "strict": false, "skills": ["./skills/docx"] });
        let plugins = serde_json::json!({ "version": 2, "plugins": {
            "pdf@mk": installed("pdf", serde_json::json!({ "strict": true })),
            "docs@mk": installed("docs", listed),
            "off@mk": installed("off", serde_json::json!({})),
        }});
        let file = claude.join("plugins/installed_plugins.json");
        std::fs::write(file, plugins.to_string()).expect("file");
        let on = r#"{ "enabledPlugins": { "pdf@mk": true, "docs@mk": true, "off@mk": false } }"#;
        std::fs::write(claude.join("settings.json"), on).expect("file");
        let on = "[plugins.\"pdf@mk\"]\nenabled = true\n";
        std::fs::write(codex.join("config.toml"), on).expect("file");

        let others = PersonSkills { claude_code: Some(claude), agents: None, codex: Some(codex) };
        let repository = FileGlobalSkillRepository::new(dir.path(), others);
        let found = repository.list().await.expect("list");
        let names: Vec<_> = found.skills.iter().map(|own| own.slug().as_str()).collect();
        assert_eq!(names, ["docs-docx", "pdf-open", "pdf-extra", "pdf-sign"]);
        assert!(found.unreadable.is_empty());
        let find = async |name: &str| {
            let slug = SkillSlug::new(name).expect("slug");
            repository.find_by_slug(&slug).await.expect("find")
        };
        let place = find("pdf-open").await.expect("skill").place().cloned().expect("place");
        assert!(place.has_more && place.folder.ends_with("open"), "{place:?}");
        assert!(find("docs-art").await.is_none() && find("off-hidden").await.is_none());
    }
}
