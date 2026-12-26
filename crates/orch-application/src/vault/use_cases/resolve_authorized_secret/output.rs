//! [`ResolveAuthorizedSecretOutput`].

/// Resolved secret bytes (never exposed on list/get HTTP routes).
pub struct ResolveAuthorizedSecretOutput {
    /// Raw secret value.
    pub value: Vec<u8>,
}
