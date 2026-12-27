//! [`FileDocumentSourceRepository`].

use application::knowledge::ports::DocumentSourceRepository;
use application::shared::ports::PortError;
use domain::{DocumentSources, ProjectId};
use serde::{Deserialize, Serialize};

use crate::project::ProjectFiles;

const FILE: &str = "knowledge-sources.json";

#[derive(Debug, Default, Serialize, Deserialize)]
struct SourcesFile {
    documents: Option<Vec<String>>,
}

/// Documents that a team chose, in its repository.
pub struct FileDocumentSourceRepository {
    files: ProjectFiles,
}

impl FileDocumentSourceRepository {
    /// Creates the repository.
    #[must_use]
    pub const fn new(files: ProjectFiles) -> Self {
        Self { files }
    }
}

#[async_trait::async_trait]
impl DocumentSourceRepository for FileDocumentSourceRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<Option<DocumentSources>, PortError> {
        let file: SourcesFile = self.files.read(project_id, FILE).await?;
        file.documents.map(DocumentSources::new).transpose().map_err(PortError::rejected)
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        sources: &DocumentSources,
    ) -> Result<(), PortError> {
        let documents = Some(sources.paths().to_vec());
        let change = |file: &mut SourcesFile| {
            file.documents = documents;
            Ok(())
        };
        self.files.change(project_id, FILE, change).await
    }
}
