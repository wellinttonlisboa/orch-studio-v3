//! [`DocumentSourcesDto`].

use application::knowledge::use_cases::{DocumentSourceView, GetDocumentSourcesOutput};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Documents that agents may be reminded of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DocumentSourcesDto {
    /// Folders and files that were chosen.
    pub sources: Vec<DocumentSourceDto>,
    /// Folders and files that are often good and nobody chose.
    pub suggestions: Vec<String>,
}

/// A place that was chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DocumentSourceDto {
    /// Its path in the project.
    pub path: String,
    /// How many documents it has now.
    pub documents: u32,
}

/// The places to choose instead of the ones before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct DocumentSourcesInputDto {
    /// Paths in the project.
    pub paths: Vec<String>,
}

impl From<DocumentSourceView> for DocumentSourceDto {
    fn from(value: DocumentSourceView) -> Self {
        Self { path: value.path, documents: value.documents }
    }
}

impl From<GetDocumentSourcesOutput> for DocumentSourcesDto {
    fn from(value: GetDocumentSourcesOutput) -> Self {
        let sources = value.sources.into_iter().map(Into::into).collect();
        Self { sources, suggestions: value.suggestions }
    }
}
