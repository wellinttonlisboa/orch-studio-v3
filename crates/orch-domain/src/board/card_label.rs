//! [`CardLabel`] value object within a taxonomy group.

use super::card_label_id::CardLabelId;
use super::error::BoardError;
use super::label_group_id::LabelGroupId;

/// A single selectable label chip in delivery taxonomy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardLabel {
    id: CardLabelId,
    group_id: LabelGroupId,
    name: String,
    /// Hex or semantic swatch token (e.g. `zinc`, `amber`).
    swatch: String,
}

impl CardLabel {
    /// Creates a label.
    pub fn new(
        id: CardLabelId,
        group_id: LabelGroupId,
        name: impl Into<String>,
        swatch: impl Into<String>,
    ) -> Result<Self, BoardError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(BoardError::InvalidCardLabelName(name));
        }
        let swatch = swatch.into();
        if swatch.trim().is_empty() {
            return Err(BoardError::InvalidCardLabelSwatch(swatch));
        }
        Ok(Self { id, group_id, name, swatch })
    }

    /// Label id.
    #[must_use]
    pub fn id(&self) -> &CardLabelId {
        &self.id
    }

    /// Parent group id.
    #[must_use]
    pub fn group_id(&self) -> &LabelGroupId {
        &self.group_id
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Muted swatch token.
    #[must_use]
    pub fn swatch(&self) -> &str {
        &self.swatch
    }
}
