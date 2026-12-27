//! List journal IPC query payload.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Filters for listing journal rows over IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ListJournalEntriesRequest {
    /// Substring search.
    pub search: Option<String>,
    /// Project id filter.
    #[serde(default)]
    pub project_ids: Vec<String>,
    /// Card id filter.
    #[serde(default)]
    pub card_ids: Vec<String>,
    /// Actor kind token.
    pub actor_kind: Option<String>,
    /// Source filters.
    #[serde(default)]
    pub sources: Vec<String>,
    /// CLI provider filter.
    pub cli_provider: Option<String>,
    /// Sort token.
    pub sort: Option<String>,
    /// Page size.
    pub limit: Option<usize>,
    /// Page offset.
    pub offset: Option<usize>,
}
