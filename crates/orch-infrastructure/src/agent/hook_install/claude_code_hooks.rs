use std::path::Path;

use async_trait::async_trait;
use orch_application::agent::ports::AgentHookInstaller;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, InstalledHookFile, ProjectPath};

use super::managed_hooks::{merge_settings_hooks, remove_settings_hooks, settings_has_orch_hooks};

const SETTINGS_PATH: &str = ".claude/settings.json";

pub struct ClaudeCodeHookInstaller {
    kind: AgentKind,
}

impl ClaudeCodeHookInstaller {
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

impl Default for ClaudeCodeHookInstaller {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentHookInstaller for ClaudeCodeHookInstaller {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    async fn install_hooks(
        &self,
        project_root: &ProjectPath,
        orch_cli_command: &str,
    ) -> Result<Vec<InstalledHookFile>, PortError> {
        let root = Path::new(project_root.as_str());
        Ok(vec![merge_settings_hooks(root, SETTINGS_PATH, orch_cli_command)?])
    }

    async fn remove_hooks(
        &self,
        project_root: &ProjectPath,
    ) -> Result<Vec<InstalledHookFile>, PortError> {
        Ok(vec![remove_settings_hooks(Path::new(project_root.as_str()), SETTINGS_PATH)?])
    }

    async fn inspect_hooks(&self, project_root: &ProjectPath) -> Result<bool, PortError> {
        settings_has_orch_hooks(Path::new(project_root.as_str()), SETTINGS_PATH)
    }
}
