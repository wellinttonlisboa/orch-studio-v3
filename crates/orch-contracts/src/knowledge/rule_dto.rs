use orch_domain::ProjectRule;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct RuleDto {
    pub id: String,
    pub name: String,
    pub description: String,
    pub severity: String,
    pub scope: String,
    pub pattern: String,
    pub created_at_unix_ms: i64,
    pub updated_at_unix_ms: i64,
}

impl From<ProjectRule> for RuleDto {
    fn from(value: ProjectRule) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            description: value.description().to_owned(),
            severity: value.severity().as_str().to_owned(),
            scope: value.scope().as_str().to_owned(),
            pattern: value.pattern().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
