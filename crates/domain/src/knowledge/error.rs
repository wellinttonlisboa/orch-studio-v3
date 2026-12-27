//! Knowledge bounded-context errors.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KnowledgeError {
    #[error("request.invalid_id: {0}")]
    InvalidId(String),
    #[error("request.invalid_name")]
    InvalidTitle(String),
    /// A memory says nothing, or too much.
    #[error("knowledge.invalid_memory")]
    InvalidMemory,
    /// A memory seems to have a password or a key.
    #[error("knowledge.holds_credential")]
    HoldsCredential,
    /// Nobody can read this place of the project.
    #[error("knowledge.invalid_source: {0}")]
    InvalidSource(String),
    /// A word that is not one of the known ones.
    #[error("request.invalid_value: {0}")]
    Unknown(String),
    #[error("knowledge.status_not_reachable")]
    InvalidAdrStatusTransition { from: &'static str, to: &'static str },
}
