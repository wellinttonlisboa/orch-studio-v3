//! Registry overview transport contract.

use domain::RegistryOverview;
use serde::{Deserialize, Serialize};
use specta::Type;

use super::effective_item_dto::EffectiveItemDto;
use super::registry_dto::RegistryDto;

/// Registry page payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RegistryOverviewDto {
    /// Registries.
    pub registries: Vec<RegistryDto>,
    /// Effective skills.
    pub skills: Vec<EffectiveItemDto>,
    /// Effective rules.
    pub rules: Vec<EffectiveItemDto>,
    /// Effective hooks.
    pub hooks: Vec<EffectiveItemDto>,
    /// Effective workflows.
    pub workflows: Vec<EffectiveItemDto>,
    /// Effective profiles.
    pub profiles: Vec<EffectiveItemDto>,
    /// Clone count.
    pub cache_registries: u32,
    /// Cache bytes.
    #[specta(type = f64)]
    pub cache_bytes: u64,
    /// Lockfile text.
    pub lockfile: String,
}

impl From<RegistryOverview> for RegistryOverviewDto {
    fn from(value: RegistryOverview) -> Self {
        Self {
            registries: value.registries().iter().map(RegistryDto::from).collect(),
            skills: value.skills().iter().map(EffectiveItemDto::from).collect(),
            rules: value.rules().iter().map(EffectiveItemDto::from).collect(),
            hooks: value.hooks().iter().map(EffectiveItemDto::from).collect(),
            workflows: value.workflows().iter().map(EffectiveItemDto::from).collect(),
            profiles: value.profiles().iter().map(EffectiveItemDto::from).collect(),
            cache_registries: value.cache().registry_count(),
            cache_bytes: value.cache().bytes(),
            lockfile: value.lockfile_text().to_owned(),
        }
    }
}
