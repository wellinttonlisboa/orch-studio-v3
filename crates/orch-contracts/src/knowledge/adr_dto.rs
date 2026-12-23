//! ADR transport contract.

use orch_domain::Adr;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Architecture decision record on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct AdrDto {
    /// Stable ADR id.
    pub id: String,
    /// Short title.
    pub title: String,
    /// Background context.
    pub context: String,
    /// Decision text.
    pub decision: String,
    /// Consequences text.
    pub consequences: String,
    /// Status token.
    pub status: String,
    /// Created at (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<Adr> for AdrDto {
    fn from(value: Adr) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            title: value.title().to_owned(),
            context: value.context().to_owned(),
            decision: value.decision().to_owned(),
            consequences: value.consequences().to_owned(),
            status: value.status().as_str().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
