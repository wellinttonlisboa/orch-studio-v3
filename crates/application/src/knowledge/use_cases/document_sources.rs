//! Documents for the memory of a project: [`GetDocumentSourcesHandler`] and
//! [`SaveDocumentSourcesHandler`].

use domain::{DocumentSources, KnowledgeSource, ProjectId};

use crate::knowledge::ports::{DocumentSourceRepository, ProjectDocument};
use crate::knowledge::services::KnowledgeBase;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// A place that was chosen, and how many documents it has now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSourceView {
    /// Its path in the project.
    pub path: String,
    /// Documents that agents may be reminded of.
    pub documents: u32,
    /// The ones that nobody read yet.
    pub waiting: u32,
    /// The ones where nothing could be read.
    pub unread: Vec<String>,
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
    base: KnowledgeBase<'a>,
}

impl<'a> GetDocumentSourcesHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(projects: &'a dyn ProjectRepository, base: KnowledgeBase<'a>) -> Self {
        Self { projects, base }
    }

    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<GetDocumentSourcesOutput, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let project = self.projects.find_by_id(&project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        let KnowledgeBase { sources, documents, index, .. } = self.base;
        let chosen = sources.load(&project_id).await?.unwrap_or_default();
        self.base.refresh(&project).await?;
        let there = documents.list(project.path(), &chosen).await?;
        let known = index.stamps(&project_id).await?;
        let empty = index.empty_documents(&project_id).await?;
        let waits = |own: &ProjectDocument| {
            let stamp = known.get(&(KnowledgeSource::Document, own.path.clone()));
            stamp.is_none_or(|stamp| *stamp != own.stamp)
        };
        let view = |path: &String| {
            let own = there.iter().filter(|own| chosen.that_has(&own.path) == Some(path));
            let own: Vec<_> = own.collect();
            let count = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
            // A text file without a text is what its writer wanted.
            let nothing = |own: &&&ProjectDocument| own.takes_long && empty.contains(&own.path);
            DocumentSourceView {
                path: path.clone(),
                documents: count(own.len()),
                waiting: count(own.iter().filter(|own| waits(own)).count()),
                unread: own.iter().filter(nothing).map(|own| own.path.clone()).collect(),
            }
        };
        let sources = chosen.paths().iter().map(view).collect();
        let mut suggestions = documents.suggestions(project.path()).await;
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
