//! [`AgentRuleSynchronizer`] outbound port.

use async_trait::async_trait;
use orch_domain::{AgentKind, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use crate::shared::ports::PortError;

/// Per-provider rule steering file writer.
#[async_trait]
pub trait AgentRuleSynchronizer: Send + Sync {
    /// Adapter metadata.
    fn kind(&self) -> &AgentKind;

    /// Writes Orch-managed steering files under `project_root`.
    async fn sync_rules(
        &self,
        project_root: &ProjectPath,
        canonical: &CanonicalProjectRules,
    ) -> Result<Vec<SyncedRuleFile>, PortError>;
}
