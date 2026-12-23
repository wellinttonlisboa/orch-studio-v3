//! [`AgentHookInstaller`] provider hook adapters.

use orch_domain::{AgentKind, InstalledHookFile, ProjectPath};

use crate::shared::ports::PortError;

/// Installs or removes Orch-managed native CLI hooks for one provider.
#[async_trait::async_trait]
pub trait AgentHookInstaller: Send + Sync {
    /// Provider this installer manages.
    fn kind(&self) -> &AgentKind;

    /// Writes Orch-tagged hook entries for the provider.
    async fn install_hooks(
        &self,
        project_root: &ProjectPath,
        orch_cli_command: &str,
    ) -> Result<Vec<InstalledHookFile>, PortError>;

    /// Removes only Orch-tagged hook entries.
    async fn remove_hooks(
        &self,
        project_root: &ProjectPath,
    ) -> Result<Vec<InstalledHookFile>, PortError>;

    /// Returns whether Orch hooks are currently installed.
    async fn inspect_hooks(&self, project_root: &ProjectPath) -> Result<bool, PortError>;
}
