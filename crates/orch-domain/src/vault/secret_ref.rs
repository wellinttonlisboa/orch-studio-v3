//! Canonical `vault:<scope>/<key>` references.

use crate::ProjectId;

use super::error::SecretVaultError;
use super::secret_key::SecretKey;
use super::secret_scope::SecretScope;

/// Stable secret pointer without embedding the raw value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SecretRef {
    scope: SecretScope,
    key: SecretKey,
}

impl SecretRef {
    /// Builds a reference from scope and key.
    pub fn new(scope: SecretScope, key: SecretKey) -> Self {
        Self { scope, key }
    }

    /// Parses `vault:global/KEY` or `vault:project:<id>/KEY`.
    pub fn parse(raw: &str) -> Result<Self, SecretVaultError> {
        let rest = raw
            .strip_prefix("vault:")
            .ok_or_else(|| SecretVaultError::InvalidReference(raw.to_owned()))?;
        let (scope_part, key_part) = rest
            .split_once('/')
            .ok_or_else(|| SecretVaultError::InvalidReference(raw.to_owned()))?;
        let key = SecretKey::new(key_part)?;
        let scope = if scope_part == "global" {
            SecretScope::Global
        } else if let Some(project_id) = scope_part.strip_prefix("project:") {
            SecretScope::Project(
                ProjectId::new(project_id)
                    .map_err(|e| SecretVaultError::InvalidReference(e.to_string()))?,
            )
        } else {
            return Err(SecretVaultError::InvalidReference(raw.to_owned()));
        };
        Ok(Self { scope, key })
    }

    /// Canonical reference string (never includes secret bytes).
    #[must_use]
    pub fn canonical(&self) -> String {
        match &self.scope {
            SecretScope::Global => format!("vault:global/{}", self.key.as_str()),
            SecretScope::Project(id) => {
                format!("vault:project:{}/{}", id.as_str(), self.key.as_str())
            }
        }
    }

    /// Scope partition.
    #[must_use]
    pub fn scope(&self) -> &SecretScope {
        &self.scope
    }

    /// Key within the scope.
    #[must_use]
    pub fn key(&self) -> &SecretKey {
        &self.key
    }
}
