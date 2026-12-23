//! [`GetReadModelStatusOutput`].

use orch_domain::ReadModelStatus;

/// Index status snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetReadModelStatusOutput {
    /// Aggregate statistics.
    pub status: ReadModelStatus,
}
