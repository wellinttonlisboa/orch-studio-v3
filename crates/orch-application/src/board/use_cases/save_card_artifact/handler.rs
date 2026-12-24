use orch_domain::{CardId, ProjectId};

use super::query::SaveCardArtifactQuery;
use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::shared::ports::PortError;

pub struct SaveCardArtifactHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
}

impl<'a> SaveCardArtifactHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
    ) -> Self {
        Self { boards, artifacts }
    }

    pub async fn handle(&self, query: SaveCardArtifactQuery) -> Result<(), PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        self.artifacts.write(&project_id, card, &query.relative_path, &query.content).await
    }
}
