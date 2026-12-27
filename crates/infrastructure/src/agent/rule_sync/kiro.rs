//! Kiro steering rule synchronizer.

use application::agent::ports::AgentRuleSynchronizer;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use super::managed_file::write_managed_markdown;

/// Writes `.kiro/steering/code-studio.md`.
pub struct KiroRuleSynchronizer {
    kind: AgentKind,
}

impl KiroRuleSynchronizer {
    /// Constructs the synchronizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("kiro").expect("slug"), "Kiro", 60)
                .expect("kind"),
        }
    }
}

impl Default for KiroRuleSynchronizer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentRuleSynchronizer for KiroRuleSynchronizer {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    async fn sync_rules(
        &self,
        project_root: &ProjectPath,
        canonical: &CanonicalProjectRules,
    ) -> Result<Vec<SyncedRuleFile>, PortError> {
        let file = write_managed_markdown(
            std::path::Path::new(project_root.as_str()),
            ".kiro/steering/code-studio.md",
            "# Code Studio (managed)",
            canonical.body(),
        )?;
        Ok(vec![file])
    }
}
