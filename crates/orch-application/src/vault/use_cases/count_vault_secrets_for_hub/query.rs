//! [`CountVaultSecretsForHubQuery`].

use orch_domain::ProjectId;

/// Hub rollup counts for vault secrets.
pub struct CountVaultSecretsForHubQuery {
    /// Active project id.
    pub project_id: ProjectId,
}
