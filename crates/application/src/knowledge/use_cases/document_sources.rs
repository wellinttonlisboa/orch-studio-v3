//! Documents for the memory of a project: [`GetDocumentSourcesHandler`] and
//! [`SaveDocumentSourcesHandler`].

use domain::{DocumentSources, ProjectId};

use crate::knowledge::ports::{DocumentSourceRepository, ProjectDocuments};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// A place that was chosen, and how many documents it has now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSourceView {
    /// Its path in the project.
    pub path: String,
    /// Documents that agents may be reminded of.
    pub documents: u32,
}

/// What was chosen, and what could be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetDocumentSourcesOutput {
    /// The places.
    pub sources: Vec<DocumentSourceView>,
    /// Places that are often good and nobody chose.
    pub suggestions: Vec<String>,
}

/// Tells the documents of a project.
pub struct GetDocumentSourcesHandler<'a> {
    projects: &'a dyn ProjectRepository,
    sources: &'a dyn DocumentSourceRepository,
    documents: &'a dyn ProjectDocuments,
}

impl<'a> GetDocumentSourcesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        projects: &'a dyn ProjectRepository,
        sources: &'a dyn DocumentSourceRepository,
        documents: &'a dyn ProjectDocuments,
    ) -> Self {
        Self { projects, sources, documents }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<GetDocumentSourcesOutput, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let chosen = self.sources.load(&project_id).await?.unwrap_or_default();
        let documents = self.documents.list(project.path(), &chosen).await?;
        let count = |path: &str| {
            let own = documents.iter().filter(|own| chosen.that_has(&own.path) == Some(path));
            u32::try_from(own.count()).unwrap_or(u32::MAX)
        };
        let sources = chosen.paths().iter();
        let sources = sources
            .map(|path| DocumentSourceView { path: path.clone(), documents: count(path) })
            .collect();
        let mut suggestions = self.documents.suggestions(project.path()).await;
        suggestions.retain(|own| chosen.that_has(own).is_none());
        Ok(GetDocumentSourcesOutput { sources, suggestions })
    }
}

/// Chooses the documents of a project.
pub struct SaveDocumentSourcesHandler<'a> {
    sources: &'a dyn DocumentSourceRepository,
}

impl<'a> SaveDocumentSourcesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(sources: &'a dyn DocumentSourceRepository) -> Self {
        Self { sources }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String, paths: Vec<String>) -> Result<(), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let sources = DocumentSources::new(paths).map_err(PortError::rejected)?;
        self.sources.save(&project_id, &sources).await
    }
}
