//! Upsert secret HTTP body.

use serde::{Deserialize, Serialize};
use specta::Type;

/// Stores secret bytes and metadata together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct UpsertSecretBody {
    /// `global` or `project` scope route token.
    pub scope: String,
    /// Project id when scope is `project`.
    pub project_id: Option<String>,
    /// Secret key (`SCREAMING_SNAKE_CASE`).
    pub key: String,
    /// Human label.
    pub label: String,
    /// Optional description.
    pub description: Option<String>,
    /// Allowed agent profile slugs.
    pub allowed_agent_profile_slugs: Vec<String>,
    /// UTF-8 secret value.
    pub value: String,
}
