//! [`SkillFolder`].

use std::collections::BTreeSet;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use application::shared::ports::PortError;
use domain::{
    Skill, SkillCatalog, SkillOrigin, SkillPlace, SkillProblem, SkillSlug, UnreadableSkill,
};
use tracing::warn;

use super::skill_markdown::parse_skill_markdown;

pub(super) const SKILL_FILE: &str = "SKILL.md";

/// A folder with a `<slug>/SKILL.md` for each skill.
#[derive(Debug, Clone)]
pub struct SkillFolder {
    path: PathBuf,
    /// How a person is told of it.
    shown: String,
    origin: SkillOrigin,
    /// Links may not leave this folder. A person may link what they want in their own.
    within: Option<PathBuf>,
    /// Comes before the name of each skill, for the ones that a plugin brings.
    plugin: Option<String>,
    /// The only skill that counts here, when they are told one by one.
    only: Option<String>,
}

impl SkillFolder {
    /// `relative` of a project. What a repository brings may not lead out of it.
    pub(super) fn of_project(root: &Path, relative: &str, origin: SkillOrigin) -> Self {
        let (path, shown) = (root.join(relative), relative.to_owned());
        Self { path, shown, origin, within: Some(root.to_owned()), plugin: None, only: None }
    }

    /// A folder of the person.
    pub(super) fn of_person(path: PathBuf, origin: SkillOrigin) -> Self {
        Self {
            shown: path.display().to_string(),
            path,
            origin,
            within: None,
            plugin: None,
            only: None,
        }
    }

    /// What a plugin installed in `root` says that has skills: a folder of them, or one alone.
    pub(super) fn of_plugin(root: &Path, relative: &str, name: &str, origin: SkillOrigin) -> Self {
        let mut path = root.join(relative.trim_start_matches("./"));
        let mut only = None;
        if path.join(SKILL_FILE).is_file() {
            only = path.file_name().map(|own| own.to_string_lossy().into_owned());
            path.pop();
        }
        let (plugin, within) = (Some(name.to_owned()), Some(root.to_owned()));
        Self { shown: path.display().to_string(), path, origin, within, plugin, only }
    }

    /// The name by which the app knows the skill of a folder.
    fn slug_of(&self, folder: &str) -> Option<SkillSlug> {
        let slug = self.plugin.as_ref().map(|plugin| format!("{plugin}-{folder}"));
        SkillSlug::new(slug.unwrap_or_else(|| folder.to_owned())).ok()
    }

    /// The folder of a skill, when it may be one of here.
    fn folder_of<'a>(&self, slug: &'a SkillSlug) -> Option<&'a str> {
        let folder = match &self.plugin {
            Some(plugin) => slug.as_str().strip_prefix(plugin.as_str())?.strip_prefix('-')?,
            None => slug.as_str(),
        };
        self.only.as_ref().is_none_or(|only| only == folder).then_some(folder)
    }

    fn unreadable(&self, name: &str, problem: SkillProblem) -> UnreadableSkill {
        UnreadableSkill { place: format!("{}/{name}", self.shown), problem }
    }

    /// Nothing when there is no such skill here.
    fn read(&self, slug: &SkillSlug) -> std::io::Result<Option<Skill>> {
        let Some(name) = self.folder_of(slug) else { return Ok(None) };
        let folder = self.path.join(name);
        let file = folder.join(SKILL_FILE);
        match std::fs::symlink_metadata(&file).map_err(|error| (error.kind(), error)) {
            Ok(_) => {}
            // A file beside the folders is not a skill.
            Err((ErrorKind::NotFound | ErrorKind::NotADirectory, _)) => return Ok(None),
            Err((_, error)) => return Err(error),
        }
        let folder = folder.canonicalize()?;
        if let Some(root) = &self.within {
            let root = root.canonicalize()?;
            if !folder.starts_with(&root) || !file.canonicalize()?.starts_with(&root) {
                return Err(Error::other("a link leaves the project"));
            }
        }
        let text = std::fs::read_to_string(&file)?;
        let updated_at = std::fs::metadata(&file)?.modified()?;
        let updated_at = updated_at.duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let updated_at = i64::try_from(updated_at).unwrap_or(0);
        let skill = parse_skill_markdown(slug, &text, updated_at).map_err(Error::other)?;
        let mut entries = std::fs::read_dir(&folder)?.flatten().map(|entry| entry.file_name());
        let has_more = entries.any(|name| {
            let name = name.to_string_lossy();
            name != SKILL_FILE && !name.starts_with('.')
        });
        // Windows gives whole paths in a form that most programs do not take.
        let folder = folder.display().to_string();
        let folder = folder.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(folder);
        Ok(Some(skill.found_in(self.origin, SkillPlace { folder, has_more })))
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
        names.retain(|name| self.only.as_ref().is_none_or(|only| only == name));
        names.sort();
        Ok(names)
    }
}

/// The skills of many folders. The first one that has a name keeps it, also when it cannot be
/// read there: [`find_skill`] gives the same.
pub(super) async fn list_skills(
    folders: impl FnOnce() -> Vec<SkillFolder> + Send + 'static,
) -> Result<SkillCatalog, PortError> {
    in_background(move || {
        let mut catalog = SkillCatalog::default();
        let mut seen = BTreeSet::new();
        for folder in &folders() {
            let names = folder.names().unwrap_or_else(|error| {
                warn!(folder = folder.shown, %error, "skip unreadable folder of skills");
                let (place, problem) = (folder.shown.clone(), SkillProblem::Unreadable);
                catalog.unreadable.push(UnreadableSkill { place, problem });
                vec![]
            });
            for name in names {
                let Some(slug) = folder.slug_of(&name) else {
                    // A person cannot correct the name of what a plugin brings.
                    if folder.plugin.is_none() && folder.path.join(&name).join(SKILL_FILE).is_file()
                    {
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
    folders: impl FnOnce() -> Vec<SkillFolder> + Send + 'static,
    slug: SkillSlug,
) -> Result<Option<Skill>, PortError> {
    in_background(move || {
        for folder in &folders() {
            match folder.read(&slug) {
                Ok(None) => {}
                Ok(skill) => return Ok(skill),
                Err(error) => {
                    let name = folder.folder_of(&slug).unwrap_or_default();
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

pub(super) async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, PortError> + Send + 'static,
) -> Result<T, PortError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| PortError::Repository(format!("skills task: {error}")))?
}
