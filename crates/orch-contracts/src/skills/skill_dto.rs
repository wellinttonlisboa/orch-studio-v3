//! Skill transport contract.

use orch_domain::Skill;
use serde::{Deserialize, Serialize};
use specta::Type;
use utoipa::ToSchema;

/// Project skill on the wire.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type, ToSchema)]
pub struct SkillDto {
    /// Skill slug.
    pub slug: String,
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Markdown body.
    pub body_markdown: String,
    /// Tags.
    pub tags: Vec<String>,
    /// Updated at unix ms.
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<Skill> for SkillDto {
    fn from(value: Skill) -> Self {
        Self {
            slug: value.slug().as_str().to_owned(),
            name: value.name().to_owned(),
            description: value.description().to_owned(),
            body_markdown: value.body_markdown().to_owned(),
            tags: value.tags().to_vec(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}
