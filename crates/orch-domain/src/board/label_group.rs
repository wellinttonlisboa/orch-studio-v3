//! [`LabelGroup`] aggregate for delivery taxonomy.

use super::card_label::CardLabel;
use super::error::BoardError;
use super::label_group_id::LabelGroupId;

/// Named group of card labels (Settings → Delivery → Labels & Taxonomy).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelGroup {
    id: LabelGroupId,
    name: String,
    /// When set, group is scoped to one project; otherwise global.
    project_id: Option<String>,
    labels: Vec<CardLabel>,
    ordinal: u32,
}

impl LabelGroup {
    /// Creates an empty label group.
    pub fn new(
        id: LabelGroupId,
        name: impl Into<String>,
        project_id: Option<String>,
        ordinal: u32,
    ) -> Result<Self, BoardError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(BoardError::InvalidLabelGroupName(name));
        }
        Ok(Self { id, name, project_id, labels: Vec::new(), ordinal })
    }

    /// Group id.
    #[must_use]
    pub fn id(&self) -> &LabelGroupId {
        &self.id
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Optional project scope.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        self.project_id.as_deref()
    }

    /// Sort order.
    #[must_use]
    pub fn ordinal(&self) -> u32 {
        self.ordinal
    }

    /// Labels in the group.
    #[must_use]
    pub fn labels(&self) -> &[CardLabel] {
        &self.labels
    }

    /// Replaces all labels in the group.
    pub fn set_labels(&mut self, labels: Vec<CardLabel>) {
        self.labels = labels;
    }
}
