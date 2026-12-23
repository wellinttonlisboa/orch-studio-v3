//! [`CanonicalRulesLoader`] outbound port.

use async_trait::async_trait;
use orch_domain::{CanonicalProjectRules, ProjectId};

use crate::shared::ports::PortError;

/// Loads merged project steering markdown.
#[async_trait]
pub trait CanonicalRulesLoader: Send + Sync {
    /// Reads `AGENTS.md` and optional `.orch-v3/knowledge/rules/` content.
    async fn load(&self, project_id: &ProjectId) -> Result<CanonicalProjectRules, PortError>;
}
