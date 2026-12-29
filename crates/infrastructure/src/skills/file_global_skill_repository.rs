//! File-backed [`GlobalSkillRepository`].

use std::io::ErrorKind;
use std::path::PathBuf;

use application::shared::ports::PortError;
use application::skills::ports::GlobalSkillRepository;
use domain::{Skill, SkillSlug};
use tracing::warn;

use super::skill_markdown::{parse_skill_markdown, render_skill_markdown};
use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

const SKILL_FILE: &str = "SKILL.md";

/// Markdown skill store under `<config_dir>/skills/<slug>/SKILL.md`.
#[derive(Debug)]
pub struct FileGlobalSkillRepository {
    root: PathBuf,
}

impl FileGlobalSkillRepository {
    /// Creates the repository rooted at `root` (typically `config_dir.join("skills")`).
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn skill_path(&self, slug: &SkillSlug) -> PathBuf {
        self.root.join(slug.as_str()).join(SKILL_FILE)
    }
}

#[async_trait::async_trait]
impl GlobalSkillRepository for FileGlobalSkillRepository {
    async fn list(&self) -> Result<Vec<Skill>, PortError> {
        let root = self.root.clone();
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
            match self.find_by_slug(&slug).await {
                Ok(skill) => out.extend(skill),
                Err(error) => warn!(skill = slug.as_str(), %error, "skip unreadable skill"),
            }
        }
        Ok(out)
    }

    async fn find_by_slug(&self, slug: &SkillSlug) -> Result<Option<Skill>, PortError> {
        let path = self.skill_path(slug);
        if !path.exists() {
            return Ok(None);
        }
        guard_persistence_file_path(&path, "global skill")?;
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

    async fn save(&self, skill: &Skill) -> Result<(), PortError> {
        let path = self.skill_path(skill.slug());
        let rendered = render_skill_markdown(skill);
        atomic_write(&path, rendered.as_bytes()).await
    }

    async fn delete(&self, slug: &SkillSlug) -> Result<(), PortError> {
        let path = self.skill_path(slug);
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
    use super::*;

    #[tokio::test]
    async fn a_skill_that_cannot_be_read_does_not_hide_the_others() {
        let dir = tempfile::tempdir().expect("temp");
        for (name, content) in [("binary", &b"\xff\xfe"[..]), ("plain", b"Body")] {
            tokio::fs::create_dir_all(dir.path().join(name)).await.expect("dir");
            tokio::fs::write(dir.path().join(name).join(SKILL_FILE), content).await.expect("write");
        }
        let repository = FileGlobalSkillRepository::new(dir.path().to_path_buf());
        let list = repository.list().await.expect("list");
        assert_eq!(list.iter().map(|s| s.slug().as_str()).collect::<Vec<_>>(), ["plain"]);
    }
}
