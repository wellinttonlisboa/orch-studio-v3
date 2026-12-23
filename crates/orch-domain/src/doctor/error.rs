//! Doctor bounded context errors.

/// Domain validation failures for doctor value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DoctorError {
    /// Invalid check id slug.
    #[error("invalid doctor check id: {0}")]
    InvalidCheckId(String),
}
