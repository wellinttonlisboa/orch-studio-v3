//! Project rule transport contract.

use orch_domain::ProjectRule;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Project rule on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct RuleDto {
    /// Stable rule id.
    pub id: String,
    /// Rule name.
    pub name: String,
    /// Human description.
    pub description: String,
    /// Severity token.
    pub severity: String,
    /// Scope token.
    pub scope: String,
    /// Match pattern.
    pub pattern: String,
    /// Created at (Unix ms).
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// Last updated at (Unix ms).
    #[specta(type = f64)]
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
