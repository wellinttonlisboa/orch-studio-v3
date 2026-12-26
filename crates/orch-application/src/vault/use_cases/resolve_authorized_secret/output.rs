//! [`ResolveAuthorizedSecretOutput`].

use std::fmt;

/// Resolved secret bytes (never exposed on list/get HTTP routes).
pub struct ResolveAuthorizedSecretOutput {
    /// Raw secret value.
    pub value: Vec<u8>,
}

impl fmt::Debug for ResolveAuthorizedSecretOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolveAuthorizedSecretOutput").field("value", &"[REDACTED]").finish()
    }
}
