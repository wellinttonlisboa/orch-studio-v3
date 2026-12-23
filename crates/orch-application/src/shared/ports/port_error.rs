//! Infrastructure port failures.

use thiserror::Error;

/// Errors surfaced by outbound adapters.
#[derive(Debug, Error)]
pub enum PortError {
    /// I/O failure.
    #[error("io: {0}")]
    Io(String),

    /// Persistence / config failure.
    #[error("repository: {0}")]
    Repository(String),

    /// Agent probe failure.
    #[error("agent: {0}")]
    Agent(String),
}
