use crate::board::ports::{BoardRepository, CardArtifactStore};
use crate::shared::ports::PortError;
use orch_domain::{CardId, ProjectId};

pub struct SaveCardArtifactQuery {
    pub project_id: String,
    pub card_id: String,
    pub relative_path: String,
    pub content: String,
}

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
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let card_id = CardId::new(query.card_id).map_err(PortError::rejected)?;
        let board = self.boards.load(&project_id).await?;
        let card = board.card(&card_id).ok_or_else(|| PortError::missing("card.not_found", ""))?;
        self.artifacts.write(&project_id, card, &query.relative_path, &query.content).await
    }
}
