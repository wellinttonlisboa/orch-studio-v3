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
    #[must_use]
    pub fn new(
        kind: AgentKindSlug,
        files: Vec<InstalledHookFile>,
        installed: bool,
        errors: Vec<String>,
    ) -> Self {
        Self { kind, files, installed, errors }
    }

    #[must_use]
    pub fn kind(&self) -> &AgentKindSlug {
        &self.kind
    }

    #[must_use]
    pub fn files(&self) -> &[InstalledHookFile] {
        &self.files
    }

    #[must_use]
    pub const fn installed(&self) -> bool {
        self.installed
    }

    #[must_use]
    pub fn errors(&self) -> &[String] {
        &self.errors
    }
}
