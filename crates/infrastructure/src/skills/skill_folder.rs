//! [`SkillFolder`].

use std::collections::BTreeSet;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use application::shared::ports::PortError;
use domain::{Skill, SkillCatalog, SkillOrigin, SkillProblem, SkillSlug, UnreadableSkill};
use tracing::warn;

use super::skill_markdown::parse_skill_markdown;

const SKILL_FILE: &str = "SKILL.md";

/// A folder with a `<slug>/SKILL.md` for each skill.
#[derive(Debug, Clone)]
pub struct SkillFolder {
    path: PathBuf,
    /// How a person is told of it.
    shown: String,
    origin: SkillOrigin,
    /// Links may not leave this folder. A person may link what they want in their own.
    within: Option<PathBuf>,
}

impl SkillFolder {
    /// `relative` of a project. What a repository brings may not lead out of it.
    pub(super) fn of_project(root: &Path, relative: &str, origin: SkillOrigin) -> Self {
        let (path, shown) = (root.join(relative), relative.to_owned());
        Self { path, shown, origin, within: Some(root.to_owned()) }
    }

    /// A folder of the person.
    pub(super) fn of_person(path: PathBuf, origin: SkillOrigin) -> Self {
        Self { shown: path.display().to_string(), path, origin, within: None }
    }

    fn unreadable(&self, name: &str, problem: SkillProblem) -> UnreadableSkill {
        UnreadableSkill { place: format!("{}/{name}", self.shown), problem }
    }

    /// Nothing when there is no such skill here.
    fn read(&self, slug: &SkillSlug) -> std::io::Result<Option<Skill>> {
        let file = self.path.join(slug.as_str()).join(SKILL_FILE);
        match std::fs::symlink_metadata(&file).map_err(|error| (error.kind(), error)) {
            Ok(_) => {}
            // A file beside the folders is not a skill.
            Err((ErrorKind::NotFound | ErrorKind::NotADirectory, _)) => return Ok(None),
            Err((_, error)) => return Err(error),
        }
        if let Some(root) = &self.within
            && !file.canonicalize()?.starts_with(root.canonicalize()?)
        {
            return Err(Error::other("a link leaves the project"));
        }
        let text = std::fs::read_to_string(&file)?;
        let updated_at = std::fs::metadata(&file)?.modified()?;
        let updated_at = updated_at.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let updated_at = i64::try_from(updated_at).unwrap_or(0);
        let skill = parse_skill_markdown(slug, &text, updated_at).map_err(Error::other)?;
        Ok(Some(skill.found_in(self.origin)))
    }

    fn names(&self) -> std::io::Result<Vec<String>> {
        let entries = match std::fs::read_dir(&self.path) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(vec![]),
            Err(error) => return Err(error),
        };
        let names = entries.map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()));
        let mut names = names.collect::<std::io::Result<Vec<_>>>()?;
        // Tools keep what is theirs in hidden folders.
        names.retain(|name| !name.starts_with('.'));
        names.sort();
        Ok(names)
    }
}

/// The skills of many folders. The first one that has a name keeps it, also when it cannot be
/// read there: [`find_skill`] gives the same.
pub(super) async fn list_skills(folders: Vec<SkillFolder>) -> Result<SkillCatalog, PortError> {
    in_background(move || {
        let mut catalog = SkillCatalog::default();
        let mut seen = BTreeSet::new();
        for folder in &folders {
            let names = folder.names().unwrap_or_else(|error| {
                warn!(folder = folder.shown, %error, "skip unreadable folder of skills");
                let (place, problem) = (folder.shown.clone(), SkillProblem::Unreadable);
                catalog.unreadable.push(UnreadableSkill { place, problem });
                vec![]
            });
            for name in names {
                let Ok(slug) = SkillSlug::new(name.clone()) else {
                    if folder.path.join(&name).join(SKILL_FILE).is_file() {
                        let own = folder.unreadable(&name, SkillProblem::InvalidFolder);
                        catalog.unreadable.push(own);
                    }
                    continue;
                };
                if seen.contains(&slug) {
                    continue;
                }
                match folder.read(&slug) {
                    Ok(None) => continue,
                    Ok(Some(skill)) => catalog.skills.push(skill),
                    Err(error) => {
                        warn!(folder = folder.shown, skill = name, %error, "skip unreadable skill");
                        catalog.unreadable.push(folder.unreadable(&name, SkillProblem::Unreadable));
                    }
                }
                seen.insert(slug);
            }
        }
        Ok(catalog)
    })
    .await
}

/// The skill of the first folder that has one with this name.
pub(super) async fn find_skill(
    folders: Vec<SkillFolder>,
    slug: SkillSlug,
) -> Result<Option<Skill>, PortError> {
    in_background(move || {
        for folder in &folders {
            match folder.read(&slug) {
                Ok(None) => {}
                Ok(skill) => return Ok(skill),
                Err(error) => {
                    let name = slug.as_str();
                    warn!(folder = folder.shown, skill = name, %error, "unreadable skill");
                    let subject = folder.unreadable(name, SkillProblem::Unreadable).place;
                    return Err(PortError::Refused { code: "skill.unreadable", subject });
                }
            }
        }
        Ok(None)
    })
    .await
}

async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, PortError> + Send + 'static,
) -> Result<T, PortError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| PortError::Repository(format!("skills task: {error}")))?
}
