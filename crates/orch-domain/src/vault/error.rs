//! Vault bounded context errors.

use thiserror::Error;

/// Validation and resolution failures for the native vault.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SecretVaultError {
    /// Scope token invalid.
    #[error("invalid secret scope: {0}")]
    InvalidScope(String),
    /// Key format invalid.
    #[error("invalid secret key: {0}")]
    InvalidKey(String),
    /// Reference parse failure.
    #[error("invalid secret reference: {0}")]
    InvalidReference(String),
    /// Secret not found.
    #[error("secret not found")]
    NotFound,
    /// Profile not authorized for secret.
    #[error("agent profile not authorized for secret")]
    UnauthorizedProfile,
}
