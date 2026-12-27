//! [`CanonicalRulesLoader`] outbound port.

use async_trait::async_trait;
use domain::{CanonicalProjectRules, ProjectId};

use crate::shared::ports::PortError;

/// Loads merged project steering markdown.
#[async_trait]
pub trait CanonicalRulesLoader: Send + Sync {
    /// Reads `AGENTS.md` and optional `.code/knowledge/rules/` content.
    async fn load(&self, project_id: &ProjectId) -> Result<CanonicalProjectRules, PortError>;
}
