//! [`AgentHookEntry`] per-provider hook install outcome.

use super::agent_kind::AgentKindSlug;
use super::installed_hook_file::InstalledHookFile;

/// Provider-specific hook install/remove attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentHookEntry {
    kind: AgentKindSlug,
    files: Vec<InstalledHookFile>,
    installed: bool,
    errors: Vec<String>,
}

impl AgentHookEntry {
    /// Builds a per-provider hook operation result.
    #[must_use]
    pub fn new(
        kind: AgentKindSlug,
        files: Vec<InstalledHookFile>,
        installed: bool,
        errors: Vec<String>,
    ) -> Self {
        Self { kind, files, installed, errors }
    }

    /// Detected agent kind slug.
    #[must_use]
    pub fn kind(&self) -> &AgentKindSlug {
        &self.kind
    }

    /// Paths touched during the operation.
    #[must_use]
    pub fn files(&self) -> &[InstalledHookFile] {
        &self.files
    }

    /// Whether hooks are currently installed for this provider.
    #[must_use]
    pub const fn installed(&self) -> bool {
        self.installed
    }

    /// Non-fatal errors encountered while mutating hook files.
    #[must_use]
    pub fn errors(&self) -> &[String] {
        &self.errors
    }
}
