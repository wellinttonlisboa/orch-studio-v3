//! [`ProjectGitPolicyWriter`] updates `.code/project.toml` git policy.

use async_trait::async_trait;
use domain::{ProjectGitPolicy, ProjectPath};

use crate::shared::ports::PortError;

/// Persists git policy into `.code/project.toml`.
#[async_trait]
pub trait ProjectGitPolicyWriter: Send + Sync {
    /// Updates the `[git]` section for `root`.
    async fn write_git_policy(
        &self,
        root: &ProjectPath,
        policy: &ProjectGitPolicy,
    ) -> Result<(), PortError>;
}
