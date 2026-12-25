//! [`OrchProjectGitPolicyWriter`] updates `.orch-v3/project.toml` git policy.

use async_trait::async_trait;
use orch_domain::{ProjectGitPolicy, ProjectPath};

use crate::shared::ports::PortError;

/// Persists git policy into `.orch-v3/project.toml`.
#[async_trait]
pub trait OrchProjectGitPolicyWriter: Send + Sync {
    /// Updates the `[git]` section for `root`.
    async fn write_git_policy(
        &self,
        root: &ProjectPath,
        policy: &ProjectGitPolicy,
    ) -> Result<(), PortError>;
}
