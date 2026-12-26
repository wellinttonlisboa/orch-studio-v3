//! Handler for writing a spec artifact.

use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId, SpecArtifactPath};

/// Writes artifact body to disk.
pub struct WriteCardSpecArtifactQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Relative path.
    pub relative_path: String,
    /// New contents.
    pub content: String,
}

/// Persists a spec-kit artifact.
pub struct WriteCardSpecArtifactHandler<'a> {
    boards: &'a dyn BoardRepository,
    specs: &'a dyn SpecKitStore,
}

impl<'a> WriteCardSpecArtifactHandler<'a> {
    /// Constructs the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, specs: &'a dyn SpecKitStore) -> Self {
        Self { boards, specs }
    }

    /// Runs the command.
    pub async fn handle(&self, query: WriteCardSpecArtifactQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let path = SpecArtifactPath::new(&query.relative_path)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        self.specs.write(&project_id, card, &path, &query.content).await
    }
}
