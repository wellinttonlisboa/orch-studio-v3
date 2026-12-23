use orch_domain::Adr;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct AdrDto {
    pub id: String,
    pub title: String,
    pub context: String,
    pub decision: String,
    pub consequences: String,
    pub status: String,
    pub created_at_unix_ms: i64,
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
