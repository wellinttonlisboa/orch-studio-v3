//! Persistence snapshot for [`super::Adr`].

use super::adr_id::AdrId;
use super::adr_status::AdrStatus;

/// Field bundle for rehydrating an ADR from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdrRecord {
    pub id: AdrId,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: String,
    pub status: AdrStatus,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}
