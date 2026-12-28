//! [`FsProjectDocuments`].

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use application::knowledge::ports::{ProjectDocument, ProjectDocuments};
use application::shared::ports::PortError;
use domain::{DocumentSources, PROJECT_DIR, ProjectPath, may_have_secret};

use tracing::warn;

use super::documents::{text_of_pdf, text_of_word};
use crate::project_files::all_files;
use crate::shared::safe_project_path::path_is_symlink;

/// Files that are read as text for people.
const ENDINGS: [&str; 6] = ["md", "mdx", "markdown", "txt", "rst", "adoc"];
/// Their text is taken out of them.
const OTHER_FORMATS: [&str; 2] = ["pdf", "docx"];
const LARGEST_OF_OTHERS: u64 = 40 * 1024 * 1024;
/// A strange file may never end. The others wait for it.
const PATIENCE: Duration = Duration::from_mins(1);
/// A larger one is not written by a person.
const LARGEST: u64 = 1024 * 1024;
const MOST: usize = 2_000;
const SUGGESTED: [&str; 5] = ["README.md", "docs", "doc", "documentation", "CONTRIBUTING.md"];

/// Documents in the folder of a project.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsProjectDocuments;

fn ending_of(path: &str) -> String {
    let own = Path::new(path).extension().and_then(|own| own.to_str());
    own.unwrap_or_default().to_ascii_lowercase()
}

fn takes_long(path: &str) -> bool {
    OTHER_FORMATS.contains(&ending_of(path).as_str())
}

fn is_document(path: &str) -> bool {
    ENDINGS.iter().chain(&OTHER_FORMATS).any(|own| *own == ending_of(path))
        && !may_have_secret(path)
        && !path.starts_with(&format!("{PROJECT_DIR}/"))
}

/// None for one that is gone, too large, or somewhere else.
fn stamped(root: &Path, path: String) -> Option<ProjectDocument> {
    let place = root.join(&path);
    if path_is_symlink(&place) {
        return None;
    }
    let takes_long = takes_long(&path);
    let largest = if takes_long { LARGEST_OF_OTHERS } else { LARGEST };
    let about = place.metadata().ok().filter(|own| own.is_file() && own.len() <= largest)?;
    let changed = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(ProjectDocument { path, stamp: format!("{changed}-{}", about.len()), takes_long })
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
        let place = Path::new(project.as_str()).join(path);
        let read = match ending_of(path).as_str() {
            "pdf" => text_of_pdf,
            "docx" => text_of_word,
            _ => return tokio::fs::read_to_string(place).await.ok(),
        };
        // A file that breaks the reader only ends its own work.
        let work = tokio::task::spawn_blocking(move || read(&std::fs::read(place).ok()?));
        let text = tokio::time::timeout(PATIENCE, work).await;
        text.inspect_err(|_| warn!(path, "a document took too long to read")).ok()?.ok()?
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
    async fn the_text_comes_out_of_other_formats() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/documents");
        let project = ProjectPath::new(folder).expect("path");
        let pdf = FsProjectDocuments.read(&project, "manual.pdf").await.expect("pdf");
        assert!(pdf.contains("# p. 2\n") && pdf.contains("A remarcação é grátis até 24 horas"));
        assert!(pdf.contains("sem nenhuma multa"), "a word goes on in the next line: {pdf}");
        let word = FsProjectDocuments.read(&project, "contract.docx").await.expect("word");
        assert!(
            word.contains("# Contrato\n") && word.contains("## Prazo de devolução\n"),
            "{word}"
        );
        assert!(word.contains("Boleto | 10 dias úteis"), "{word}");
        assert_eq!(FsProjectDocuments.read(&project, "broken.pdf").await, None);
        assert_eq!(FsProjectDocuments.read(&project, "scanned.pdf").await, None);
    }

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
