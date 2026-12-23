//! ADR update payload for IPC and HTTP edges.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Fields accepted when updating an existing ADR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpdateAdrInputDto {
    /// ADR title.
    pub title: String,
    /// Context section body.
    pub context: String,
    /// Decision section body.
    pub decision: String,
    /// Consequences section body.
    pub consequences: String,
    /// Optional status token.
    pub status: Option<String>,
}
