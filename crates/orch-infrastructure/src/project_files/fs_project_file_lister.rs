//! Filesystem [`ProjectFileLister`].

use std::path::Path;

use orch_application::project_files::ports::ProjectFileLister;
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectFileEntry, ProjectPath};

use crate::shared::safe_project_path::resolve_safe_relative_path;

const SKIP_DIR_NAMES: &[&str] = &[".git", "node_modules", "target"];

pub struct FsProjectFileLister;

impl Default for FsProjectFileLister {
    fn default() -> Self {
        Self::new()
    }
}

impl FsProjectFileLister {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

fn should_skip_name(name: &str) -> bool {
    SKIP_DIR_NAMES.contains(&name)
}

#[async_trait::async_trait]
impl ProjectFileLister for FsProjectFileLister {
    async fn list_directory(
        &self,
        project_path: &ProjectPath,
        root_relative: &str,
        search: Option<&str>,
    ) -> Result<Vec<ProjectFileEntry>, PortError> {
        let root = Path::new(project_path.as_str());
        let dir = if root_relative.is_empty() {
            root.to_path_buf()
        } else {
            resolve_safe_relative_path(root, root_relative)?
        };
        if !dir.is_dir() {
            return Err(PortError::Validation("not a directory".to_owned()));
        }
        let search_needle = search.map(str::to_lowercase);
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(&dir)
            .map_err(|e| PortError::Io(format!("read dir {}: {e}", dir.display())))?
        {
            let entry =
                entry.map_err(|e| PortError::Io(format!("dir entry {}: {e}", dir.display())))?;
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if should_skip_name(&file_name) {
                continue;
            }
            if let Some(needle) = search_needle.as_deref()
                && !file_name.to_lowercase().contains(needle)
            {
                continue;
            }
            let path = entry.path();
            let is_directory = path.is_dir();
            let relative_path = join_relative(root_relative, &file_name);
            entries.push(
                ProjectFileEntry::new(file_name, relative_path, is_directory)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            );
        }
        entries.sort_by(|a, b| {
            b.is_directory()
                .cmp(&a.is_directory())
                .then_with(|| a.name().to_lowercase().cmp(&b.name().to_lowercase()))
        });
        Ok(entries)
    }
}

fn join_relative(parent: &str, name: &str) -> String {
    if parent.is_empty() { name.to_owned() } else { format!("{parent}/{name}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn skips_noise_directories() {
        let dir = TempDir::new().expect("dir");
        fs::create_dir_all(dir.path().join("node_modules/pkg")).expect("nm");
        fs::create_dir_all(dir.path().join("src")).expect("src");
        fs::write(dir.path().join("src/lib.rs"), "fn main() {}").expect("write");
        let project_path = ProjectPath::new(dir.path().to_string_lossy().as_ref()).expect("path");
        let lister = FsProjectFileLister::new();
        let out = lister.list_directory(&project_path, "", None).await.expect("list");
        let names: Vec<_> = out.iter().map(|e| e.name().to_owned()).collect();
        assert!(!names.iter().any(|n| n == "node_modules"));
        assert!(names.contains(&"src".to_owned()));
    }
}
