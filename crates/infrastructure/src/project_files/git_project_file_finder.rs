//! [`GitProjectFileFinder`].

use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use application::project_files::ports::ProjectFileFinder;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ProjectFileEntry, ProjectPath};
use tokio::process::Command;

use super::skipped_folders::is_skipped;
use crate::shared::safe_project_path::path_is_symlink;

/// Where a project has no Git, looking at everything could take forever.
const MAX_WALKED: usize = 20_000;

/// Finds files in what Git knows of a project, or in its folders when it has no Git.
pub struct GitProjectFileFinder;

#[async_trait]
impl ProjectFileFinder for GitProjectFileFinder {
    async fn find(
        &self,
        project_path: &ProjectPath,
        words: &str,
        most: usize,
    ) -> Result<Vec<ProjectFileEntry>, PortError> {
        let root = PathBuf::from(project_path.as_str());
        let files = known_to_git(&root).await;
        let words = words.to_lowercase();
        let found = tokio::task::spawn_blocking(move || {
            let files = files.unwrap_or_else(|| walked(&root));
            let own = best(&with_folders(files), &words);
            // Git still knows a file that was just deleted, and nobody reads through a link.
            let there = own.into_iter().filter(|path| {
                let place = root.join(path);
                place.exists() && !path_is_symlink(&place)
            });
            there.take(most).map(|path| (root.join(&path).is_dir(), path)).collect::<Vec<_>>()
        });
        let found = found.await.map_err(|e| PortError::Io(format!("find files: {e}")))?;
        let entry = |(is_directory, path): (bool, String)| {
            let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
            // A name with two dots in a row is one that the app does not open.
            ProjectFileEntry::new(name, path, is_directory).ok()
        };
        Ok(found.into_iter().filter_map(entry).collect())
    }
}

/// Every file that Git knows of a folder or, without Git, that is in it.
pub async fn all_files(root: &Path) -> Result<Vec<String>, PortError> {
    if let Some(files) = known_to_git(root).await {
        return Ok(files);
    }
    let root = root.to_path_buf();
    let files = tokio::task::spawn_blocking(move || walked(&root)).await;
    files.map_err(|e| PortError::Io(format!("list files: {e}")))
}

async fn known_to_git(root: &Path) -> Option<Vec<String>> {
    let mut command = Command::new("git");
    command.args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"]);
    let output = command.current_dir(root).kill_on_drop(true).output().await.ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let paths = text.split('\0').filter(|path| !path.is_empty()).map(str::to_owned);
    output.status.success().then(|| paths.collect())
}

fn walked(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            if found.len() >= MAX_WALKED {
                return found;
            }
            let path = entry.path();
            // The kind of a link is a link, so a loop is never followed.
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => {
                    if !is_skipped(&entry.file_name().to_string_lossy()) {
                        folders.push(path);
                    }
                }
                Ok(kind) if kind.is_file() => {
                    if let Ok(own) = path.strip_prefix(root) {
                        found.push(own.to_string_lossy().replace('\\', "/"));
                    }
                }
                _ => {}
            }
        }
    }
    found
}

/// The files, and every folder that has one inside.
fn with_folders(files: Vec<String>) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for file in files {
        let mut folder = file.as_str();
        while let Some((parent, _)) = folder.rsplit_once('/') {
            if !all.insert(parent.to_owned()) {
                break;
            }
            folder = parent;
        }
        all.insert(file);
    }
    all
}

/// The paths with all the words, the closest to what was written first.
fn best(paths: &BTreeSet<String>, words: &str) -> Vec<String> {
    let words: Vec<&str> = words.split_whitespace().collect();
    let last = words.last().copied().unwrap_or_default();
    let mut own: Vec<_> = paths
        .iter()
        .filter_map(|path| {
            let lower = path.to_lowercase();
            if !words.iter().all(|word| lower.contains(word)) {
                return None;
            }
            let name = lower.rsplit('/').next().unwrap_or(&lower);
            let close = usize::from(name.contains(last)) + usize::from(name.starts_with(last));
            Some(((Reverse(close), path.matches('/').count(), path.len()), path))
        })
        .collect();
    own.sort();
    own.into_iter().map(|(_, path)| path.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::{GitProjectFileFinder, best, with_folders};
    use application::project_files::ports::ProjectFileFinder;
    use domain::ProjectPath;
    use std::process::Command;

    #[test]
    fn a_name_comes_before_a_folder_that_has_it_inside() {
        let files = ["src/card/list.rs", "docs/old/card.md", "src/discard.rs"];
        let all = with_folders(files.map(str::to_owned).to_vec());
        let found = best(&all, "card");
        assert_eq!(found, ["src/card", "docs/old/card.md", "src/discard.rs", "src/card/list.rs"]);
        assert_eq!(best(&all, "src list"), ["src/card/list.rs"]);
        assert_eq!(best(&all, "")[..2], ["src", "docs"]);
    }

    #[tokio::test]
    async fn what_git_ignores_stays_out() {
        let dir = tempfile::tempdir().expect("dir");
        let path = ProjectPath::new(dir.path().display().to_string()).expect("path");
        std::fs::create_dir_all(dir.path().join("build")).expect("folder");
        for (name, text) in [(".gitignore", "build/"), ("build/a.txt", ""), ("a.txt", "")] {
            std::fs::write(dir.path().join(name), text).expect("file");
        }
        let names = async || {
            let found = GitProjectFileFinder.find(&path, "a.txt", 9).await.expect("find");
            found.iter().map(|own| own.relative_path().to_owned()).collect::<Vec<_>>()
        };
        assert_eq!(names().await, ["a.txt", "build/a.txt"]);
        let git = Command::new("git").args(["init", "-q"]).current_dir(dir.path()).status();
        assert!(git.expect("git").success());
        assert_eq!(names().await, ["a.txt"]);
    }
}
