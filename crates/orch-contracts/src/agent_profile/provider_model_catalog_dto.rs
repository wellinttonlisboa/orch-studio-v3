//! Provider catalog wire type.

use orch_domain::ProviderModelCatalog;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

use super::model_entry_dto::ModelEntryDto;

/// Models available from one installed CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct ProviderModelCatalogDto {
    /// `provider_id` on the wire.
    pub provider_id: String,
    /// `provider_label` on the wire.
    pub provider_label: String,
    /// `models` on the wire.
    pub models: Vec<ModelEntryDto>,
}

impl From<ProviderModelCatalog> for ProviderModelCatalogDto {
    fn from(value: ProviderModelCatalog) -> Self {
        Self {
            provider_id: value.provider_id().as_str().to_owned(),
            provider_label: value.provider_label().to_owned(),
            models: value.models().iter().map(|m| ModelEntryDto::from(m.clone())).collect(),
        }
    }
}
