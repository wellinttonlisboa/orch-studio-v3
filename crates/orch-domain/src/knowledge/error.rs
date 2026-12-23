//! Knowledge bounded-context errors.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum KnowledgeError {
    #[error("invalid knowledge id: {0}")]
    InvalidId(String),
    #[error("invalid title: {0}")]
    InvalidTitle(String),
    #[error("invalid adr status transition from {from} to {to}")]
    InvalidAdrStatusTransition { from: &'static str, to: &'static str },
}
