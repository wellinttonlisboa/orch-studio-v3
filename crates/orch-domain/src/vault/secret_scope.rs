//! [`SecretScope`] partitions secrets between global and project stores.

use crate::ProjectId;

use super::error::SecretVaultError;

/// Whether a secret belongs to the global store or a single project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SecretScope {
    /// Application-wide secrets (`vault:global/...`).
    Global,
    /// Project-scoped secrets (`vault:project:<id>/...`).
    Project(ProjectId),
}

impl SecretScope {
    /// Stable API token prefix for routes.
    #[must_use]
    pub fn route_scope_token(&self) -> String {
        match self {
            Self::Global => "global".to_owned(),
            Self::Project(id) => format!("project:{}", id.as_str()),
        }
    }

    /// Parses `global` or `project:<project_id>` route tokens.
    pub fn from_route_tokens(
        scope: &str,
        project_id: Option<&str>,
    ) -> Result<Self, SecretVaultError> {
        match scope {
            "global" => Ok(Self::Global),
            "project" => {
                let pid = project_id.ok_or_else(|| {
                    SecretVaultError::InvalidScope("project scope requires project_id".to_owned())
                })?;
                Ok(Self::Project(
                    ProjectId::new(pid)
                        .map_err(|e| SecretVaultError::InvalidScope(e.to_string()))?,
                ))
            }
            other => Err(SecretVaultError::InvalidScope(other.to_owned())),
        }
    }
}
