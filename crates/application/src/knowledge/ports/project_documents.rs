//! [`ProjectDocuments`].

use async_trait::async_trait;
use domain::{DocumentSources, ProjectPath};

use crate::shared::ports::PortError;

/// A document in the folder of a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDocument {
    /// Its path in the project.
    pub path: String,
    /// Changes when the file does.
    pub stamp: String,
    /// Whether its text has to be taken out of another format. Nobody waits for that.
    pub takes_long: bool,
}

/// Documents of a project, as its folder has them now.
#[async_trait]
pub trait ProjectDocuments: Send + Sync {
    /// The ones of the chosen places that an agent can read as text. What Git ignores and what may
    /// have a credential stay out.
    async fn list(
        &self,
        project: &ProjectPath,
        sources: &DocumentSources,
    ) -> Result<Vec<ProjectDocument>, PortError>;

    /// The text of one, with its titles as in Markdown. None when it is gone or has no text.
    async fn read(&self, project: &ProjectPath, path: &str) -> Option<String>;

    /// Places where projects often have their documents, that this one has.
    async fn suggestions(&self, project: &ProjectPath) -> Vec<String>;
}
