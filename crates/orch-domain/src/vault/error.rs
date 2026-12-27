//! Vault bounded context errors.

use thiserror::Error;

/// Validation and resolution failures for the native vault.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SecretVaultError {
    /// Scope token invalid.
    #[error("request.invalid_value: {0}")]
    InvalidScope(String),
    /// Key format invalid.
    #[error("request.invalid_id: {0}")]
    InvalidKey(String),
    /// Reference parse failure.
    #[error("request.invalid_id: {0}")]
    InvalidReference(String),
    /// Secret not found.
    #[error("vault.not_found")]
    NotFound,
    /// Profile not authorized for secret.
    #[error("vault.not_authorized")]
    UnauthorizedProfile,
}
