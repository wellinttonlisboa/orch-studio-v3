//! [`SprintCardLink`] value object.

use crate::{CardId, ProjectId};

use super::error::SprintError;

/// Reference to a board card included in sprint scope.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SprintCardLink {
    project_id: ProjectId,
    card_id: CardId,
}

impl SprintCardLink {
    /// Constructs a validated link.
    pub fn new(project_id: ProjectId, card_id: CardId) -> Self {
        Self { project_id, card_id }
    }

    /// Parses wire form `project_id:card_id`.
    pub fn parse(raw: &str) -> Result<Self, SprintError> {
        let (project_raw, card_raw) =
            raw.split_once(':').ok_or_else(|| SprintError::InvalidCardLink(raw.to_owned()))?;
        let project_id = ProjectId::new(project_raw)
            .map_err(|_| SprintError::InvalidCardLink(raw.to_owned()))?;
        let card_id =
            CardId::new(card_raw).map_err(|_| SprintError::InvalidCardLink(raw.to_owned()))?;
        Ok(Self::new(project_id, card_id))
    }

    /// Canonical wire token.
    #[must_use]
    pub fn as_wire_token(&self) -> String {
        format!("{}:{}", self.project_id.as_str(), self.card_id.as_str())
    }

    /// Owning project id.
    #[must_use]
    pub fn project_id(&self) -> &ProjectId {
        &self.project_id
    }

    /// Linked card id.
    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }
}
