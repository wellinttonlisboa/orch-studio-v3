//! Claude Code rule synchronizer.

use async_trait::async_trait;
use orch_application::agent::ports::AgentRuleSynchronizer;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use super::managed_file::write_managed_markdown;

/// Writes `.claude/rules/orch-studio.md`.
pub struct ClaudeCodeRuleSynchronizer {
    kind: AgentKind,
}

impl ClaudeCodeRuleSynchronizer {
    /// Constructs the synchronizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(
                AgentKindSlug::new("claude_code").expect("slug"),
                "Claude Code",
                10,
            )
            .expect("kind"),
        }
    }
}

impl Default for ClaudeCodeRuleSynchronizer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentRuleSynchronizer for ClaudeCodeRuleSynchronizer {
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
            ".claude/rules/orch-studio.md",
            "# Orch Studio (managed)",
            canonical.body(),
        )?;
        Ok(vec![file])
    }
}
