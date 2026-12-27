//! Knowledge bounded-context errors.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KnowledgeError {
    #[error("request.invalid_id: {0}")]
    InvalidId(String),
    #[error("request.invalid_name")]
    InvalidTitle(String),
    #[error("knowledge.status_not_reachable")]
    InvalidAdrStatusTransition { from: &'static str, to: &'static str },
}
