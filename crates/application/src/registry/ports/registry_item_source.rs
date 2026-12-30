//! [`RegistryItemSource`].

use async_trait::async_trait;
use domain::{CommitSha, Registry, RegistryItem};

use crate::shared::ports::PortError;

/// Reads items from a clone at a commit.
#[async_trait]
pub trait RegistryItemSource: Send + Sync {
    /// Items of `registry` at `commit`.
    async fn items_at(
        &self,
        registry: &Registry,
        commit: &CommitSha,
    ) -> Result<Vec<RegistryItem>, PortError>;

    /// Display name from `registry.toml`, if present.
    async fn manifest_name(
        &self,
        registry: &Registry,
        commit: &CommitSha,
    ) -> Result<Option<String>, PortError>;
}
