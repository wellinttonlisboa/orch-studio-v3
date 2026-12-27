//! Handler for reading a spec artifact.

use crate::board::ports::BoardRepository;
use crate::sdd::ports::SpecKitStore;
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId, SpecArtifactPath};

/// Reads one artifact path.
pub struct ReadCardSpecArtifactQuery {
    /// Project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
    /// Relative artifact path.
    pub relative_path: String,
}

/// Artifact body.
pub struct ReadCardSpecArtifactOutput {
    /// File contents.
    pub content: String,
}

/// Reads one spec-kit artifact.
pub struct ReadCardSpecArtifactHandler<'a> {
    boards: &'a dyn BoardRepository,
    specs: &'a dyn SpecKitStore,
}

impl<'a> ReadCardSpecArtifactHandler<'a> {
    /// Constructs the handler.
    #[must_use]
    pub const fn new(boards: &'a dyn BoardRepository, specs: &'a dyn SpecKitStore) -> Self {
        Self { boards, specs }
    }

    /// Runs the query.
    pub async fn handle(
        &self,
        query: ReadCardSpecArtifactQuery,
    ) -> Result<ReadCardSpecArtifactOutput, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let path = SpecArtifactPath::new(&query.relative_path).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        let content = self.specs.read(&project_id, card, &path).await?;
        Ok(ReadCardSpecArtifactOutput { content })
    }
}
