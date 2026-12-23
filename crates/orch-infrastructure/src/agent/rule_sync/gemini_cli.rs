//! Gemini CLI rule synchronizer.

use async_trait::async_trait;
use orch_application::agent::ports::AgentRuleSynchronizer;
use orch_application::shared::ports::PortError;
use orch_domain::{
    AgentKind, AgentKindSlug, CanonicalProjectRules, ProjectPath, SyncedRuleAction, SyncedRuleFile,
};

use super::managed_file::{upsert_marked_section, write_managed_markdown};

/// Writes `.gemini/orch-studio.md` and updates `GEMINI.md` section.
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
            ".gemini/orch-studio.md",
            "# Orch Studio (managed)",
            canonical.body(),
        )?;
        let root = sync_gemini_root(project_root, canonical.body())?;
        Ok(vec![managed, root])
    }
}

fn sync_gemini_root(project_root: &ProjectPath, body: &str) -> Result<SyncedRuleFile, PortError> {
    use super::managed_file::{ORCH_BEGIN, ORCH_END};
    let path = std::path::Path::new(project_root.as_str()).join("GEMINI.md");
    let relative = "GEMINI.md".to_owned();
    let existing = if path.is_file() {
        std::fs::read_to_string(&path).map_err(|e| PortError::Io(format!("read GEMINI.md: {e}")))?
    } else {
        String::new()
    };
    let desired = upsert_marked_section(&existing, body);
    if path.is_file() && existing == desired {
        return Ok(SyncedRuleFile::new(relative, SyncedRuleAction::Unchanged));
    }
    if !desired.contains(ORCH_BEGIN) || !desired.contains(ORCH_END) {
        return Err(PortError::Io("failed to build GEMINI managed section".to_owned()));
    }
    std::fs::write(&path, &desired).map_err(|e| PortError::Io(format!("write GEMINI.md: {e}")))?;
    let action =
        if existing == desired { SyncedRuleAction::Unchanged } else { SyncedRuleAction::Written };
    Ok(SyncedRuleFile::new(relative, action))
}

#[cfg(test)]
mod tests {
    use super::GeminiCliRuleSynchronizer;
    use orch_application::agent::ports::AgentRuleSynchronizer;
    use orch_domain::SyncedRuleAction;
    use orch_domain::{CanonicalProjectRules, ProjectPath};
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
        assert!(files.iter().any(|f| f.relative_path() == ".gemini/orch-studio.md"));
        assert!(files.iter().any(|f| f.relative_path() == "GEMINI.md"));
        let second = syncer.sync_rules(&path, &canonical).await.expect("again");
        assert!(second.iter().all(|f| f.action() == SyncedRuleAction::Unchanged));
    }
}
