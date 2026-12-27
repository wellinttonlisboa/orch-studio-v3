//! [`FsProjectDocuments`].

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use application::knowledge::ports::{ProjectDocument, ProjectDocuments};
use application::shared::ports::PortError;
use domain::{DocumentSources, PROJECT_DIR, ProjectPath, may_have_secret};

use crate::project_files::all_files;
use crate::shared::safe_project_path::path_is_symlink;

/// Files that are read as text for people.
const ENDINGS: [&str; 6] = ["md", "mdx", "markdown", "txt", "rst", "adoc"];
/// A larger one is not written by a person.
const LARGEST: u64 = 1024 * 1024;
const MOST: usize = 2_000;
const SUGGESTED: [&str; 5] = ["README.md", "docs", "doc", "documentation", "CONTRIBUTING.md"];

/// Documents in the folder of a project.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsProjectDocuments;

fn is_document(path: &str) -> bool {
    let ending = Path::new(path).extension().and_then(|own| own.to_str()).unwrap_or_default();
    ENDINGS.iter().any(|own| own.eq_ignore_ascii_case(ending))
        && !may_have_secret(path)
        && !path.starts_with(&format!("{PROJECT_DIR}/"))
}

/// None for one that is gone, too large, or somewhere else.
fn stamped(root: &Path, path: String) -> Option<ProjectDocument> {
    let place = root.join(&path);
    if path_is_symlink(&place) {
        return None;
    }
    let about = place.metadata().ok().filter(|own| own.is_file() && own.len() <= LARGEST)?;
    let changed = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(ProjectDocument { path, stamp: format!("{changed}-{}", about.len()) })
}

#[async_trait::async_trait]
impl ProjectDocuments for FsProjectDocuments {
    async fn list(
        &self,
        project: &ProjectPath,
        sources: &DocumentSources,
    ) -> Result<Vec<ProjectDocument>, PortError> {
        if sources.paths().is_empty() {
            return Ok(Vec::new());
        }
        let root = PathBuf::from(project.as_str());
        let mut files = all_files(&root).await?;
        files.retain(|own| is_document(own) && sources.that_has(own).is_some());
        files.sort();
        files.truncate(MOST);
        let look = move || files.into_iter().filter_map(|own| stamped(&root, own)).collect();
        tokio::task::spawn_blocking(look)
            .await
            .map_err(|e| PortError::Io(format!("list documents: {e}")))
    }

    async fn read(&self, project: &ProjectPath, path: &str) -> Option<String> {
        tokio::fs::read_to_string(Path::new(project.as_str()).join(path)).await.ok()
    }

    async fn suggestions(&self, project: &ProjectPath) -> Vec<String> {
        let root = Path::new(project.as_str());
        SUGGESTED
            .iter()
            .filter(|own| root.join(own).exists())
            .map(|own| (*own).to_owned())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_documents_of_the_chosen_places_come() {
        let dir = tempfile::tempdir().expect("dir");
        for (name, text) in [
            ("README.md", "Hi"),
            ("docs/pay/refund.md", "# Refunds\n90 days"),
            ("docs/logo.png", "x"),
            ("docs/prod.env", "x"),
            ("src/notes.md", "x"),
            (".code/knowledge/x.md", "x"),
        ] {
            let path = dir.path().join(name);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
            std::fs::write(path, text).expect("write");
        }
        let project = ProjectPath::new(dir.path().display().to_string()).expect("path");
        let sources = DocumentSources::new(vec!["docs".into(), "README.md".into(), "gone".into()]);
        let own = FsProjectDocuments.list(&project, &sources.expect("sources")).await;
        let own: Vec<_> = own.expect("list").into_iter().map(|own| own.path).collect();
        assert_eq!(own, ["README.md", "docs/pay/refund.md"]);
        assert_eq!(FsProjectDocuments.suggestions(&project).await, ["README.md", "docs"]);
    }
}
