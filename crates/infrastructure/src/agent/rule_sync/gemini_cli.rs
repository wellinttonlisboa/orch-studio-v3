//! Gemini CLI rule synchronizer.

use application::agent::ports::AgentRuleSynchronizer;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleFile};

use super::managed_file::{write_gemini_marked_section, write_managed_markdown};

/// Writes `.gemini/code-studio.md` and updates `GEMINI.md` section.
pub struct GeminiCliRuleSynchronizer {
    kind: AgentKind,
}

impl GeminiCliRuleSynchronizer {
    /// Constructs the synchronizer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("gemini_cli").expect("slug"), "Gemini CLI", 50)
                .expect("kind"),
        }
    }
}

impl Default for GeminiCliRuleSynchronizer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentRuleSynchronizer for GeminiCliRuleSynchronizer {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    async fn sync_rules(
        &self,
        project_root: &ProjectPath,
        canonical: &CanonicalProjectRules,
    ) -> Result<Vec<SyncedRuleFile>, PortError> {
        let managed = write_managed_markdown(
            std::path::Path::new(project_root.as_str()),
            ".gemini/code-studio.md",
            "# Code Studio (managed)",
            canonical.body(),
        )?;
        let root = write_gemini_marked_section(
            std::path::Path::new(project_root.as_str()),
            canonical.body(),
        )?;
        Ok(vec![managed, root])
    }
}

#[cfg(test)]
mod tests {
    use super::GeminiCliRuleSynchronizer;
    use application::agent::ports::AgentRuleSynchronizer;
    use domain::SyncedRuleAction;
    use domain::{CanonicalProjectRules, ProjectPath};
    use tempfile::TempDir;

    #[tokio::test]
    async fn sync_writes_gemini_paths() {
        let dir = TempDir::new().expect("tempdir");
        let path =
            ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("project path");
        let syncer = GeminiCliRuleSynchronizer::new();
        let canonical = CanonicalProjectRules::new("Rule body".to_owned());
        let files = syncer.sync_rules(&path, &canonical).await.expect("sync");
        assert_eq!(files.len(), 2);
        assert!(files.iter().any(|f| f.relative_path() == ".gemini/code-studio.md"));
        assert!(files.iter().any(|f| f.relative_path() == "GEMINI.md"));
        let second = syncer.sync_rules(&path, &canonical).await.expect("again");
        assert!(second.iter().all(|f| f.action() == SyncedRuleAction::Unchanged));
    }
}
