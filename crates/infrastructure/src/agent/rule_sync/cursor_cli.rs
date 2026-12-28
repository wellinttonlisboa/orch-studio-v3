//! Cursor CLI rule synchronizer.

use application::agent::ports::AgentRuleSynchronizer;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use super::managed_file::write_managed_raw;

const CURSOR_MDC_PREFIX: &str = "---\ndescription: Code Studio managed rules\nglobs: *\nalwaysApply: true\n---\n\n# Code Studio (managed)\n";

/// Writes `.cursor/rules/code-studio.mdc`.
pub struct CursorCliRuleSynchronizer {
    kind: AgentKind,
}

impl CursorCliRuleSynchronizer {
    /// Constructs the synchronizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("cursor_cli").expect("slug"), "Grok Build", 30)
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
        use super::managed_file::{RULES_BEGIN, RULES_END};
        let body = format!("{CURSOR_MDC_PREFIX}{RULES_BEGIN}\n{}\n{RULES_END}\n", canonical.body());
        let file = write_managed_raw(
            std::path::Path::new(project_root.as_str()),
            ".cursor/rules/code-studio.mdc",
            &body,
        )?;
        Ok(vec![file])
    }
}
