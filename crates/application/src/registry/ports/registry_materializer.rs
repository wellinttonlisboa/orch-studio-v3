//! [`RegistryMaterializer`].

use async_trait::async_trait;
use domain::{EffectiveItem, ProjectId};

use crate::shared::ports::PortError;

/// Writes the effective set into the project without clobbering user content.
#[async_trait]
pub trait RegistryMaterializer: Send + Sync {
    /// Materializes skills, rules, hooks, and the AGENTS.md section.
    async fn materialize(
        &self,
        project_id: &ProjectId,
        items: &[EffectiveItem],
    ) -> Result<(), PortError>;
}
