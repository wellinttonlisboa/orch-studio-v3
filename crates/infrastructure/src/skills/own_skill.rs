//! [`save_own_skill`] and [`delete_own_skill`].

use std::io::Error;
use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use domain::{Skill, SkillPlace};
use tracing::warn;

use super::skill_folder::{SKILL_FILE, in_background};
use super::skill_markdown::render_skill_markdown;
use crate::shared::safe_project_path::{atomic_write, path_is_symlink};

/// Writes a skill in `file`, in a folder of the app. A new one brings the scripts and references
/// of the one that it `replaces`, which is somewhere else.
pub(super) async fn save_own_skill(
    file: &Path,
    skill: &Skill,
    replaces: Option<&SkillPlace>,
) -> Result<(), PortError> {
    if let Some(place) = replaces.filter(|place| place.has_more && !file.exists())
        && let Some(own) = file.parent()
    {
        let (from, to) = (PathBuf::from(&place.folder), own.to_owned());
        in_background(move || {
            copy_beside(&from, &to).map_err(|error| PortError::Io(format!("copy skill: {error}")))
        })
        .await?;
    }
    // Last: before it the folder is not a skill, so a copy that stops halfway does not count.
    atomic_write(file, render_skill_markdown(skill).as_bytes()).await
}

/// Takes the skill of `file` away, with everything in its folder. `false` when there is none.
pub(super) async fn delete_own_skill(file: &Path) -> Result<bool, PortError> {
    let Some(folder) = file.parent().filter(|_| file.exists()) else { return Ok(false) };
    tokio::fs::remove_dir_all(folder)
        .await
        .map_err(|error| PortError::Repository(error.to_string()))?;
    Ok(true)
}

/// Everything of a skill but its `SKILL.md`. Links stay behind: they may lead anywhere.
fn copy_beside(from: &Path, to: &Path) -> std::io::Result<()> {
    copy_folder(from, to, &|name| name != SKILL_FILE && name != ".git")
}

fn copy_folder(from: &Path, to: &Path, takes: &dyn Fn(&str) -> bool) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (kind, target) = (entry.file_type()?, to.join(entry.file_name()));
        if !takes(&entry.file_name().to_string_lossy()) {
            continue;
        }
        if path_is_symlink(&target) {
            return Err(Error::other(format!("{} is a link", target.display())));
        }
        if kind.is_dir() {
            copy_folder(&entry.path(), &target, &|_| true)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), target)?;
        } else {
            warn!(file = %entry.path().display(), "leave a link of a skill behind");
        }
    }
    Ok(())
}
