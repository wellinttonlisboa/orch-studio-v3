//! [`AgentHookInstaller`] provider hook adapters.

use domain::{AgentKind, InstalledHookFile, ProjectPath};

use crate::shared::ports::PortError;

/// Installs or removes Managed native CLI hooks for one provider.
#[async_trait::async_trait]
pub trait AgentHookInstaller: Send + Sync {
    /// Provider this installer manages.
    fn kind(&self) -> &AgentKind;

    /// Writes Managed hook entries for the provider.
    async fn install_hooks(
        &self,
        project_root: &ProjectPath,
        cli_command: &str,
    ) -> Result<Vec<InstalledHookFile>, PortError>;

    /// Removes only Managed hook entries.
    async fn remove_hooks(
        &self,
        project_root: &ProjectPath,
    ) -> Result<Vec<InstalledHookFile>, PortError>;

    /// Returns whether Code Studio hooks are currently installed.
    async fn inspect_hooks(&self, project_root: &ProjectPath) -> Result<bool, PortError>;
}
