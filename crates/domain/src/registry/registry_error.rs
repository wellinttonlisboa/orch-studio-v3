//! Registry validation failures.

/// Errors raised by registry value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RegistryError {
    /// Registry id is empty or has characters that are not allowed.
    #[error("registry.invalid_id: {0}")]
    InvalidId(String),
    /// Git URL is empty or not a usable remote.
    #[error("registry.invalid_url: {0}")]
    InvalidUrl(String),
    /// Tag or branch name is empty or unsafe.
    #[error("registry.invalid_ref: {0}")]
    InvalidRef(String),
    /// Layer is not Organization, User, or Workspace.
    #[error("registry.invalid_layer: {0}")]
    InvalidLayer(String),
    /// Commit SHA is not hexadecimal of a usable length.
    #[error("registry.invalid_sha: {0}")]
    InvalidSha(String),
    /// Item slug is not kebab-case.
    #[error("registry.invalid_slug: {0}")]
    InvalidSlug(String),
    /// Version is empty.
    #[error("registry.invalid_version: {0}")]
    InvalidVersion(String),
    /// Display name is empty.
    #[error("registry.invalid_name")]
    InvalidName,
    /// Item kind is unknown.
    #[error("registry.invalid_kind: {0}")]
    InvalidKind(String),
    /// Content hash is not a SHA-256 hex digest.
    #[error("registry.invalid_hash: {0}")]
    InvalidHash(String),
}
