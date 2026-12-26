//! [`ModelEntry`] in a provider catalog.

use super::model_id::ModelId;
use super::reasoning_effort::ReasoningEffort;

/// One selectable model for a detected CLI provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelEntry {
    model_id: ModelId,
    label: String,
    supported_reasoning_efforts: Vec<ReasoningEffort>,
}

impl ModelEntry {
    /// Declares a catalog model row.
    pub fn new(
        model_id: ModelId,
        label: impl Into<String>,
        supported_reasoning_efforts: Vec<ReasoningEffort>,
    ) -> Self {
        Self { model_id, label: label.into(), supported_reasoning_efforts }
    }

    #[must_use]
    /// Returns `model_id`.
    pub fn model_id(&self) -> &ModelId {
        &self.model_id
    }

    #[must_use]
    /// Returns `label`.
    pub fn label(&self) -> &str {
        &self.label
    }

    #[must_use]
    /// Returns `supported_reasoning_efforts`.
    pub fn supported_reasoning_efforts(&self) -> &[ReasoningEffort] {
        &self.supported_reasoning_efforts
    }
}
