//! Doctor bounded context errors.

/// Domain validation failures for doctor value objects.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DoctorError {
    /// Invalid check id slug.
    #[error("request.invalid_id: {0}")]
    InvalidCheckId(String),
}
