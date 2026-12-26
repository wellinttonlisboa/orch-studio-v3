//! Catalog model entry wire type.

use orch_domain::ModelEntry;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// One model row in a provider catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct ModelEntryDto {
    /// `model_id` on the wire.
    pub model_id: String,
    /// `label` on the wire.
    pub label: String,
    /// `supported_reasoning_efforts` on the wire.
    pub supported_reasoning_efforts: Vec<String>,
}

impl From<ModelEntry> for ModelEntryDto {
    fn from(value: ModelEntry) -> Self {
        Self {
            model_id: value.model_id().as_str().to_owned(),
            label: value.label().to_owned(),
            supported_reasoning_efforts: value
                .supported_reasoning_efforts()
                .iter()
                .map(|e| e.as_str().to_owned())
                .collect(),
        }
    }
}
