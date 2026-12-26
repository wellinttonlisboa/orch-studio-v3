//! Get card rollout state.

use crate::board::ports::{BoardRepository, CardArtifactStore, CardRolloutStore};
use crate::shared::ports::PortError;
use orch_domain::{CardId, CardRolloutRecord, CardType, ProjectId};

/// Loads rollout state for a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardRolloutQuery {
    /// Owning project id.
    pub project_id: String,
    /// Card id.
    pub card_id: String,
}

/// Rollout aggregate and artifact presence flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetCardRolloutOutput {
    /// Persisted rollout record (bootstrapped when missing).
    pub record: CardRolloutRecord,
    /// Whether `release.md` exists.
    pub has_release_markdown: bool,
    /// Whether `postmortem.md` exists.
    pub has_postmortem_markdown: bool,
    /// Whether this card is a hotfix (needs postmortem).
    pub requires_postmortem: bool,
}

pub struct GetCardRolloutHandler<'a> {
    boards: &'a dyn BoardRepository,
    artifacts: &'a dyn CardArtifactStore,
    rollouts: &'a dyn CardRolloutStore,
}

impl<'a> GetCardRolloutHandler<'a> {
    #[must_use]
    pub const fn new(
        boards: &'a dyn BoardRepository,
        artifacts: &'a dyn CardArtifactStore,
        rollouts: &'a dyn CardRolloutStore,
    ) -> Self {
        Self { boards, artifacts, rollouts }
    }

    pub async fn handle(
        &self,
        query: GetCardRolloutQuery,
    ) -> Result<GetCardRolloutOutput, PortError> {
        let project_id =
            ProjectId::new(query.project_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let card_id =
            CardId::new(query.card_id).map_err(|e| PortError::Validation(e.to_string()))?;
        let board = self.boards.load(&project_id).await?;
        let card = board
            .card(&card_id)
            .ok_or_else(|| PortError::Validation("card not found".to_owned()))?;
        let spec_md = self
            .artifacts
            .read(&project_id, card, "spec.md")
            .await
            .ok()
            .filter(|body| !body.trim().is_empty());
        let record = self.rollouts.load(&project_id, card, spec_md.as_deref()).await?;
        let has_release_markdown =
            self.rollouts.release_markdown_present(&project_id, card).await?;
        let has_postmortem_markdown =
            self.rollouts.postmortem_markdown_present(&project_id, card).await?;
        let requires_postmortem = card.card_type() == CardType::Hotfix;
        Ok(GetCardRolloutOutput {
            record,
            has_release_markdown,
            has_postmortem_markdown,
            requires_postmortem,
        })
    }
}
