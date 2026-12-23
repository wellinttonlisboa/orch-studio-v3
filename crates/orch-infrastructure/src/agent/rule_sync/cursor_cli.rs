//! Cursor CLI rule synchronizer.

use async_trait::async_trait;
use orch_application::agent::ports::AgentRuleSynchronizer;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use super::managed_file::write_managed_raw;

const CURSOR_MDC_PREFIX: &str = "---\ndescription: Orch Studio managed rules\nglobs: *\nalwaysApply: true\n---\n\n# Orch Studio (managed)\n";

/// Writes `.cursor/rules/orch-studio.mdc`.
pub struct CursorCliRuleSynchronizer {
    kind: AgentKind,
}

impl CursorCliRuleSynchronizer {
    /// Constructs the synchronizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Cursor CLI", 30)
                .expect("kind"),
        }
    }
}

impl Default for CursorCliRuleSynchronizer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentRuleSynchronizer for CursorCliRuleSynchronizer {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    async fn sync_rules(
        &self,
        project_root: &ProjectPath,
        canonical: &CanonicalProjectRules,
    ) -> Result<Vec<SyncedRuleFile>, PortError> {
        use super::managed_file::{ORCH_BEGIN, ORCH_END};
        let body = format!("{CURSOR_MDC_PREFIX}{ORCH_BEGIN}\n{}\n{ORCH_END}\n", canonical.body());
        let file = write_managed_raw(
            std::path::Path::new(project_root.as_str()),
            ".cursor/rules/orch-studio.mdc",
            &body,
        )?;
        Ok(vec![file])
    }
}
